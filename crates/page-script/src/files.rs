//! The files of one run: what the page's scripts have and what they lack.
use crate::address::resolve;
use crate::skip::skipped;
use protocol::{Body, Need, ScriptRequest};
use resources::{MediaType, Policies, Subresource, Url, same_site};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// Most files one page can ask for. The manifest has the same bound.
const MAX_NEEDS: usize = 128;

#[derive(Clone, Copy)]
pub struct File<'a> {
    pub media: MediaType,
    pub body: &'a str,
}

pub struct Files {
    loaded: BTreeMap<Need, Body>,
    /// What the page's own markup says. The broker enforces its headers.
    policies: RefCell<Policies>,
    inline: bool,
    last: bool,
    needs: RefCell<BTreeSet<Need>>,
    pub page: Url,
    pub imports: RefCell<BTreeMap<String, String>>,
    /// Modules that the page's own modules import by name. They belong to
    /// those files, unlike what a running script asks for.
    parts: RefCell<BTreeSet<String>>,
}

impl Files {
    pub fn new(input: &ScriptRequest, page: Url) -> Self {
        Self {
            loaded: input.files.iter().cloned().collect(),
            policies: RefCell::default(),
            inline: input.inline,
            last: input.last,
            needs: RefCell::default(),
            page,
            imports: RefCell::default(),
            parts: RefCell::default(),
        }
    }

    /// Note what a module of the page names in its import statements.
    pub fn admit(&self, name: &str, source: &str) {
        self.parts.borrow_mut().extend(self.named(name, source));
    }

    /// Whether every file that a module of the page imports is here. Finding
    /// them without running anything saves a run for each level.
    pub fn graph(&self, name: &str, source: Option<&str>) -> bool {
        let mut complete = true;
        let mut seen = BTreeSet::new();
        let mut open = vec![];
        match source {
            Some(source) => {
                self.admit(name, source);
                open.extend(self.named(name, source));
            }
            None => open.push(name.to_owned()),
        }
        while let Some(url) = open.pop() {
            if !seen.insert(url.clone()) {
                continue;
            }
            self.parts.borrow_mut().insert(url.clone());
            match self.find(Subresource::Script, &url) {
                None => complete = false,
                Some(None) => {}
                Some(Some(file)) => open.extend(self.named(&url, file.body)),
            }
        }
        complete
    }

    fn named(&self, name: &str, source: &str) -> Vec<String> {
        let parts = crate::imports::named(source).into_iter();
        parts.filter_map(|part| self.resolve(name, part)).collect()
    }

    pub fn module(&self, address: &str) -> Option<Option<File<'_>>> {
        let kind = match self.parts.borrow().contains(address) {
            true => Subresource::Script,
            false => Subresource::Code,
        };
        let found = self.find(kind, address);
        if let (Subresource::Script, Some(Some(file))) = (kind, &found) {
            self.admit(address, file.body);
        }
        found
    }

    pub fn needs(&self) -> Vec<Need> {
        self.needs.borrow().iter().cloned().collect()
    }

    /// The file, nothing for one that failed, or an entry in the list of
    /// what the next run needs.
    pub fn find(&self, kind: Subresource, address: &str) -> Option<Option<File<'_>>> {
        let Ok(url) = Url::parse(address) else {
            return Some(None);
        };
        // INVARIANT: The broker makes both checks again with what it saw
        // itself. These only keep a hopeless name out of its queue.
        let named = matches!(kind, Subresource::Script | Subresource::Style);
        let own = named || same_site(self.page.origin(), &url);
        let policies = self.policies.borrow();
        let allowed = policies.permits(kind, &url, self.page.origin(), false);
        if !own || !allowed || skipped(url.origin().host()) {
            return Some(None);
        }
        let key = (kind, address.to_owned());
        if let Some(found) = self.loaded.get(&key) {
            let file = found.as_ref().and_then(|(media, bytes)| {
                let body = std::str::from_utf8(bytes).ok()?;
                Some(File {
                    media: *media,
                    body,
                })
            });
            return Some(file);
        }
        let mut needs = self.needs.borrow_mut();
        if self.last || needs.len() >= MAX_NEEDS {
            return Some(None);
        }
        needs.insert(key);
        None
    }

    /// How many script files and answers this page has asked for so far.
    pub fn scripts(&self) -> usize {
        let needs = self.needs.borrow();
        let all = self.loaded.keys().chain(needs.iter());
        all.filter(|(kind, _)| *kind != Subresource::Style).count()
    }

    /// A sheet that is here. Asking for one this late would cost a run.
    pub fn sheet(&self, address: &str) -> Option<&str> {
        let found = self.loaded.get(&(Subresource::Style, address.to_owned()));
        let (_, body) = found?.as_ref()?;
        std::str::from_utf8(body).ok()
    }

    /// One more policy from a `meta` element, which can only take away.
    pub fn restrict(&self, text: &str) {
        self.policies.borrow_mut().add_header(text);
    }

    pub fn permits_inline(&self) -> bool {
        self.inline && self.policies.borrow().permits_inline()
    }

    fn mapped(&self, name: &str) -> Option<String> {
        let map = self.imports.borrow();
        map.get(name).cloned().or_else(|| {
            let prefix = map
                .iter()
                .filter(|(k, _)| k.ends_with('/') && name.starts_with(k.as_str()));
            let (key, to) = prefix.max_by_key(|(k, _)| k.len())?;
            Some(format!("{to}{}", &name[key.len()..]))
        })
    }

    pub fn resolve(&self, base: &str, name: &str) -> Option<String> {
        let mapped = self.mapped(name);
        let bare = !name.starts_with(['/', '.']) && !name.contains("://");
        if mapped.is_none() && bare {
            return None;
        }
        source(base, mapped.as_deref().unwrap_or(name))
    }
}

/// The address that a reference in the page loads from. Nothing is sent in
/// the clear, so `http` becomes `https` here and only here.
pub fn source(base: &str, reference: &str) -> Option<String> {
    let url = resolve(base, reference)?;
    let url = Url::parse_web(&url).ok()?;
    Some(url.document_key().to_owned())
}
