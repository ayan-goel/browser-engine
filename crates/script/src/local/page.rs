//! The document, its VM and the frame for the current view.
use super::pick;
use super::wire::{Action, MAX_OFFSET, Reply, Request};
use crate::dom::{self, Dom, Shared};
use crate::offline::{self, Handles};
use crate::runtime::{Failure, Vm};
use engine::css::{self, Computed, InlinePolicy};
use engine::html::{self, Document, NodeId};
use engine::image::Images;
use engine::layout::Scene;
use engine::paint::{Painter, View};
use engine::styled;
use rquickjs::{Function, Persistent};
use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

pub struct Page {
    // Drop retained VM values before the VM that owns them.
    act: Persistent<Function<'static>>,
    vm: Vm,
    dom: Shared,
    painter: Painter,
    rejections: Rc<Cell<u32>>,
    errors: u32,
    focus: Option<NodeId>,
    request: Request,
    shown: Option<(u16, u16, u8, u32)>,
    content: u32,
}

type Styles = HashMap<NodeId, Computed>;

fn css_width(request: Request) -> f64 {
    f64::from(request.width) / f64::from(request.scale)
}

fn styles(document: &Document, width: f64) -> Styles {
    // Linked sheets and images have no loader here. A missing one behaves
    // like a failed fetch, never like a request for another file.
    css::compute_for_width(document, &|_| None, InlinePolicy::default(), width).0
}

pub fn layout(document: &Document, styles: &Styles, width: f64, painter: &Painter) -> Scene {
    styled::layout(document, styles, width, &|text, font| {
        painter.measure(text, font)
    })
}

impl Page {
    pub fn open(source: &str, request: Request) -> Result<Self, Failure> {
        let document = html::parse([source.as_bytes()], None).map_err(|_| Failure::Document)?;
        let dom = Dom::new(document);
        let vm = Vm::for_page()?;
        let rejections = vm.track_rejections();
        let act = vm.task(|ctx| {
            dom::install(ctx.clone(), dom.clone())?;
            let Handles(api) = offline::take(&dom).ok_or(rquickjs::Error::Unknown)?;
            let wrap: Function = api.restore(&ctx)?.get("wrap")?;
            let setup: Function = ctx.eval(include_str!("events.js"))?;
            let act: Function = setup.call((wrap,))?;
            Ok(Persistent::save(&ctx, act))
        })?;
        // Snapshot the sources first. A script inserted later never runs.
        let scripts = dom.borrow().scripts();
        let mut page = Self {
            act,
            vm,
            dom,
            painter: Painter::new().map_err(|_| Failure::Document)?,
            rejections,
            errors: 0,
            focus: None,
            request,
            shown: None,
            content: 0,
        };
        for script in scripts {
            let done = page.vm.turn(|ctx| ctx.eval::<(), _>(script))?;
            page.settle(done.is_none());
        }
        Ok(page)
    }

    pub fn act(&mut self, request: Request, text: &str) -> Result<(), Failure> {
        self.request = request;
        // Advance the clock first so a timer set by this event starts now.
        self.vm.wait(request.clock)?;
        match request.action {
            Action::Open => return Err(Failure::Unknown),
            Action::View => {}
            Action::Turn => {
                let done = self.vm.fire(request.clock)?;
                self.settle(done.is_none());
            }
            Action::Click => {
                let target = self.target();
                self.focus = target.filter(|&id| offline::editable(&self.dom.borrow(), id));
                if let Some(id) = target {
                    self.dispatch("click", id, None)?;
                }
            }
            Action::Type | Action::Erase => {
                // The page may have removed or disabled the field since.
                self.focus = self
                    .focus
                    .filter(|&id| offline::editable(&self.dom.borrow(), id));
                if let Some(id) = self.focus {
                    let text = (request.action == Action::Type).then_some(text);
                    self.dispatch("input", id, text)?;
                }
            }
        }
        Ok(())
    }

    fn dispatch(&mut self, kind: &str, id: NodeId, text: Option<&str>) -> Result<(), Failure> {
        let index = self.dom.borrow_mut().register(id);
        let done = self.vm.turn(|ctx| {
            let act = self.act.clone().restore(&ctx)?;
            act.call::<_, ()>((kind, index, rquickjs::prelude::Opt(text)))
        })?;
        self.settle(done.is_none());
        Ok(())
    }

    fn settle(&mut self, threw: bool) {
        let rejected = self.rejections.take();
        self.errors = self
            .errors
            .saturating_add(rejected)
            .saturating_add(u32::from(threw));
    }

    fn target(&self) -> Option<NodeId> {
        let dom = self.dom.borrow();
        let styles = styles(&dom.document, css_width(self.request));
        pick::element(&dom, &styles, self.request, &self.painter, self.offset())
    }

    fn offset(&self) -> f64 {
        let height = u32::from(self.request.height) / u32::from(self.request.scale);
        f64::from(self.request.scroll.min(self.content.saturating_sub(height)))
    }

    pub fn finish(&mut self) -> Result<(Reply, Vec<u8>), Failure> {
        let request = self.request;
        let wait = self.vm.wait(request.clock)?;
        let view = (request.width, request.height, request.scale, request.scroll);
        let dirty = self.dom.borrow_mut().document.take_dirty();
        let mut pixels = Vec::new();
        if dirty || self.shown != Some(view) {
            let dom = self.dom.borrow();
            let width = css_width(request);
            let styles = styles(&dom.document, width);
            let scene = layout(&dom.document, &styles, width, &self.painter);
            if !(0. ..=f64::from(MAX_OFFSET)).contains(&scene.height) {
                return Err(Failure::Document);
            }
            self.content = scene.height.ceil() as u32;
            let frame = View {
                width: request.width.into(),
                height: request.height.into(),
                scale: request.scale.into(),
                scroll: self.offset(),
                focus: None,
            };
            pixels = self
                .painter
                .render(&scene, &Images::default(), frame)
                .map_err(|_| Failure::Document)?;
            self.shown = Some(view);
        }
        let reply = Reply {
            document: request.document,
            operation: request.operation,
            painted: !pixels.is_empty(),
            editing: self.focus.is_some(),
            errors: std::mem::take(&mut self.errors).min(u16::MAX.into()) as u16,
            width: request.width,
            height: request.height,
            content: self.content,
            wait,
        };
        Ok((reply, pixels))
    }
}
