//! The few things that the document model asks of this process.
use crate::address::resolve;
use crate::files::{Files, source};
use crate::markup;
use crate::skip::skipped;
use protocol::ScriptRequest;
use resources::{MediaType, Subresource, Url};
use rquickjs::context::EvalOptions;
use rquickjs::convert::List;
use rquickjs::{Ctx, Exception, Function, Module, Object, Result, Value};
use std::rc::Rc;

/// The same words that the broker sends, so a page sees one browser.
const AGENT: &str = "Mozilla/5.0 (Macintosh; arm64) BrowserEngine/0.1";

pub fn install<'js>(
    ctx: &Ctx<'js>,
    input: &ScriptRequest,
    files: Rc<Files>,
) -> Result<Object<'js>> {
    let host = Object::new(ctx.clone())?;
    host.set("html", String::from_utf8_lossy(&input.html).as_ref())?;
    host.set("address", input.address.as_str())?;
    host.set("agent", AGENT)?;
    host.set("width", input.width)?;
    host.set("height", input.height)?;
    host.set("opened", input.opened as f64)?;
    host.set(
        "parse",
        Function::new(ctx.clone(), |ctx: Ctx<'js>, html: String, whole: bool| {
            markup::flat(&ctx, &html, whole)
        })?,
    )?;
    host.set(
        "resolve",
        Function::new(ctx.clone(), |base: String, reference: String| {
            // An absent value reaches the script as undefined, not as null.
            resolve(&base, &reference).into_iter().collect::<Vec<_>>()
        })?,
    )?;
    host.set(
        "file",
        Function::new(ctx.clone(), |base: String, reference: String| {
            source(&base, &reference).into_iter().collect::<Vec<_>>()
        })?,
    )?;
    let store = files.clone();
    host.set(
        "graph",
        Function::new(ctx.clone(), move |name: String, source: Option<String>| {
            store.graph(&name, source.as_deref())
        })?,
    )?;
    let view = (f64::from(input.width), f64::from(input.height));
    host.set(
        "media",
        Function::new(ctx.clone(), move |query: String| {
            engine::css::media_holds(&query, view)
        })?,
    )?;
    host.set(
        "holds",
        Function::new(ctx.clone(), |described: String, body: String| {
            engine::css::integrity_holds(&described, &body)
        })?,
    )?;
    host.set(
        "skipped",
        Function::new(ctx.clone(), |address: String| {
            Url::parse(&address).is_ok_and(|url| skipped(url.origin().host()))
        })?,
    )?;
    let store = files.clone();
    host.set(
        "displays",
        Function::new(ctx.clone(), move |texts: Vec<String>| {
            let holds = |query: &str| engine::css::media_holds(query, view);
            let mut rules = vec![];
            for pair in texts.chunks(2) {
                let sheet = match &pair[1][..] {
                    "file" => store.sheet(&pair[0]),
                    _ => Some(&pair[0][..]),
                };
                crate::shown::read(sheet.unwrap_or(""), &holds, &mut rules);
            }
            let flat = rules.into_iter();
            flat.map(|(at, value, strong)| List((at, value, strong)))
                .collect::<Vec<_>>()
        })?,
    )?;
    let store = files.clone();
    host.set(
        "load",
        Function::new(
            ctx.clone(),
            move |ctx: Ctx<'js>, kind: String, address: String| {
                let kind = match kind.as_str() {
                    "script" => Subresource::Script,
                    "code" => Subresource::Code,
                    "style" => Subresource::Style,
                    _ => Subresource::Data,
                };
                Ok::<Value<'js>, rquickjs::Error>(match store.find(kind, &address) {
                    None => Value::new_null(ctx),
                    Some(None) => Value::new_bool(ctx, false),
                    Some(Some(file)) => {
                        let out = Object::new(ctx)?;
                        out.set("status", 200)?;
                        let media = match file.media {
                            MediaType::Json => "application/json",
                            _ => "text/plain",
                        };
                        out.set("type", media)?;
                        out.set("body", file.body)?;
                        out.into_value()
                    }
                })
            },
        )?,
    )?;
    host.set(
        "run",
        Function::new(
            ctx.clone(),
            |ctx: Ctx<'js>, source: String, name: String| {
                let mut options = EvalOptions::default();
                options.strict = false;
                options.filename = Some(name);
                ctx.eval_with_options::<Value<'js>, _>(source, options)
                    .map(|_| ())
            },
        )?,
    )?;
    let store = files.clone();
    host.set(
        "module",
        Function::new(
            ctx.clone(),
            move |ctx: Ctx<'js>, source: String, name: String| {
                store.admit(&name, &source);
                Module::evaluate(ctx, name, source).map(|promise| promise.into_value())
            },
        )?,
    )?;
    let store = files.clone();
    host.set(
        "imports",
        Function::new(ctx.clone(), move |ctx: Ctx<'js>, text: String| {
            let map: Object = ctx.json_parse(text)?.get()?;
            if let Some(list) = map.get::<_, Option<Object>>("imports")? {
                for entry in list.props::<String, String>() {
                    let (name, to) = entry?;
                    if let Some(to) = resolve(store.page.as_str(), &to) {
                        store.imports.borrow_mut().insert(name, to);
                    }
                }
            }
            Ok::<_, rquickjs::Error>(())
        })?,
    )?;
    let store = files.clone();
    host.set(
        "restrict",
        Function::new(ctx.clone(), move |text: String| store.restrict(&text))?,
    )?;
    host.set(
        "inline",
        Function::new(ctx.clone(), move || files.permits_inline())?,
    )?;
    Ok(host)
}

pub struct Modules(pub Rc<Files>);

impl rquickjs::loader::Resolver for Modules {
    fn resolve<'js>(
        &mut self,
        ctx: &Ctx<'js>,
        base: &str,
        name: &str,
        _: Option<rquickjs::loader::ImportAttributes<'js>>,
    ) -> Result<String> {
        self.0
            .resolve(base, name)
            .ok_or_else(|| Exception::throw_type(ctx, &format!("Cannot resolve {name}")))
    }
}

impl rquickjs::loader::Loader for Modules {
    fn load<'js>(
        &mut self,
        ctx: &Ctx<'js>,
        name: &str,
        _: Option<rquickjs::loader::ImportAttributes<'js>>,
    ) -> Result<Module<'js, rquickjs::module::Declared>> {
        match self.0.module(name) {
            Some(Some(file)) => Module::declare(ctx.clone(), name, file.body),
            _ => Err(Exception::throw_type(
                ctx,
                &format!("Failed to fetch module {name}"),
            )),
        }
    }
}
