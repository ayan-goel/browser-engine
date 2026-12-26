use crate::dom::{self, Dom, Shared};
use crate::runtime::{Failure, Vm};
use crate::wire::WIDTH;
use engine::html::{self, Document};
use engine::image::Images;
use engine::paint::{Painter, View};
use engine::{css, styled};
use std::rc::Rc;

pub mod actions;
pub mod delegation;
pub mod key_events;
pub mod mdn;
pub mod reading_queue;

pub struct Page {
    pub vm: Vm,
    pub dom: Shared,
    painter: Painter,
}

impl Page {
    pub fn open(source: &'static str) -> Result<Self, Failure> {
        let document = html::parse([source.as_bytes()], None).map_err(|_| Failure::Script)?;
        let dom = Dom::new(document);
        let vm = Vm::for_page()?;
        vm.task(|ctx| dom::install(ctx, dom.clone()))?;
        // Snapshot sources before running any handlers. This fixture path
        // has no script loader or script execution on later insertions.
        let scripts = dom.borrow().scripts();
        for script in scripts {
            vm.eval(&script)?;
        }
        Ok(Self {
            vm,
            dom,
            painter: Painter::new().map_err(|_| Failure::Script)?,
        })
    }

    pub fn paint(&mut self) -> Result<Option<Frame>, Failure> {
        self.paint_at_height(100)
    }

    fn paint_at_height(&mut self, height: usize) -> Result<Option<Frame>, Failure> {
        let mut dom = self.dom.borrow_mut();
        if !dom.document.take_dirty() {
            return Ok(None);
        }
        render(&mut self.painter, &dom.document, height).map(Some)
    }
}

#[derive(PartialEq)]
pub struct Frame {
    pub text: Vec<String>,
    pub pixels: Vec<u8>,
}

fn render(painter: &mut Painter, document: &Document, height: usize) -> Result<Frame, Failure> {
    // The fixed frame never resizes. Match media rules at the same CSS
    // width as layout without consulting the host display.
    let (styles, _) = css::compute_for_width(
        document,
        &|_| None,
        css::InlinePolicy::default(),
        WIDTH as f64,
    );
    let scene = styled::layout(document, &styles, WIDTH as f64, &|text, font| {
        painter.measure(text, font)
    });
    let view = View {
        width: WIDTH,
        height,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let pixels = painter
        .render(&scene, &Images::default(), view)
        .map_err(|_| Failure::Script)?;
    Ok(Frame {
        text: scene.runs.into_iter().map(|run| run.text).collect(),
        pixels,
    })
}

pub fn interaction() -> Result<(), Failure> {
    let mut page = Page::open(include_str!("../fixtures/event.html"))?;
    let before = page.paint()?.ok_or(Failure::Script)?;
    assert_eq!(before.text, ["Go", "idle"]);
    assert!(page.paint()?.is_none());
    page.vm.eval("fire()")?;
    let mut last = page.paint()?.ok_or(Failure::Script)?;
    assert_eq!(last.text, ["CTUP", "end"]);
    for expected in ["CTUPAM", "CTUPAMB", "CTUPAMBL"] {
        assert!(page.vm.tick()?);
        last = page.paint()?.ok_or(Failure::Script)?;
        assert_eq!(last.text, [expected, "end"]);
    }
    assert!(!page.vm.tick()?);
    assert!(page.paint()?.is_none());
    let reference =
        b"<body style='margin:0'><main><p style='color:red'>CTUPAMBL</p><span>end</span></main>";
    let document = html::parse([reference.as_slice()], None).unwrap();
    // The same pinned fonts and software rasterizer permit exact channel
    // comparison. A reused stale frame must also differ from this reference.
    assert!(before.pixels != last.pixels);
    assert!(last == render(&mut Painter::new().unwrap(), &document, 100)?);
    Ok(())
}

pub fn navigate() -> Result<(), Failure> {
    let page = Page::open(
        r#"<p id="out">old</p><script>
        const out = document.getElementById("out");
        setTimeout(() => {
            out.textContent = "leaving";
            setTimeout(() => { out.textContent = "late"; }, 10);
        }, 1);
    </script>"#,
    )?;
    let old = Rc::downgrade(&page.dom);
    assert!(page.vm.tick()?);
    // Navigation between timer turns retires the old VM, including the
    // pending closure and its element wrapper, before creating the new one.
    drop(page);
    assert!(old.upgrade().is_none());
    let mut replacement = Page::open("<p id=out>new</p>")?;
    assert!(!replacement.vm.tick()?);
    assert_eq!(replacement.paint()?.unwrap().text, ["new"]);
    Ok(())
}

/// Pin everything that a page can name. A new engine release or binding must
/// not add an object here without a review.
pub fn surface() -> Result<(), Failure> {
    let page = Page::open("<p>x</p>")?;
    let names: String = page
        .vm
        .task(|ctx| ctx.eval(include_str!("runtime/surface.js")))?;
    let expected: Vec<_> = include_str!("../fixtures/globals.txt").lines().collect();
    if names.split(' ').collect::<Vec<_>>() != expected {
        return Err(Failure::Mismatch);
    }
    // The plain VM has the same engine objects and no document.
    Vm::new()?
        .task(|ctx| ctx.eval::<String, _>(include_str!("runtime/surface.js")))
        .map(drop)
}
