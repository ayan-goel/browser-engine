//! Small pictures of whole pages. The main thread copies a finished layout
//! and a worker paints it, so a tab's picture never delays its own page.
use super::{Painter, Session, View, ptr};
use crate::reader::sheet::{Sheet, bundled};
use crate::site::Page;

/// Four mebibytes of pixels at most, in any shape that fits.
const MAX_PIXELS: usize = 1 << 20;
/// A tab shows at least 28 points at two pixels each. Below a shorter page
/// that is the page's own background, not the tab's white.
const MIN_ROWS: usize = 56;

enum Source {
    Copied(Sheet),
    Bundled(Page, f64),
    Spent,
}

pub struct Sketch {
    source: Source,
    width: usize,
    height: usize,
    top: f64,
    done: Option<(Sheet, Vec<u8>, usize)>,
}

#[repr(C)]
pub struct Picture {
    pub(super) pixels: *const u8,
    pub(super) width: usize,
    pub(super) height: usize,
    /// Layout size in CSS pixels, and the first CSS row in the picture.
    pub(super) page_width: f64,
    pub(super) page_height: f64,
    pub(super) top: f64,
}

fn allocate(source: Source, width: usize, height: usize, top: f64) -> *mut Sketch {
    let fits = width > 0 && height > 0 && height <= MAX_PIXELS / width;
    if !fits || !top.is_finite() || top < 0. {
        return ptr::null_mut();
    }
    Box::into_raw(Box::new(Sketch {
        source,
        width,
        height,
        top,
        done: None,
    }))
}

/// # Safety
/// Borrow the live session on the main thread between events. Paint and free
/// each returned sketch once. Null means that the page is too large.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reader_sketch(
    session: *const Session,
    generation: u64,
    width: usize,
    height: usize,
    top: f64,
) -> *mut Sketch {
    // SAFETY: The caller owns the session and no event runs during the copy.
    let sheet = unsafe { session.as_ref() }
        .filter(|s| s.generation == generation)
        .and_then(|s| s.reader.sheet());
    sheet.map_or(ptr::null_mut(), |sheet| {
        allocate(Source::Copied(sheet), width, height, top)
    })
}

/// Pages are numbered 1 to 3 in reading order. No address crosses here, so
/// this entry point cannot be asked for anything that is not compiled in.
#[unsafe(no_mangle)]
pub extern "C" fn sketch_bundled(
    page: u32,
    page_width: f64,
    width: usize,
    height: usize,
) -> *mut Sketch {
    let key = match page {
        1 => crate::site::HOME,
        2 => crate::site::GUIDE,
        3 => crate::site::COLOR,
        _ => return ptr::null_mut(),
    };
    match Page::home().resolve(key) {
        Ok(page) if (200. ..=2000.).contains(&page_width) => {
            allocate(Source::Bundled(page, page_width), width, height, 0.)
        }
        _ => ptr::null_mut(),
    }
}

impl Sketch {
    fn paint(&mut self) -> Option<(Sheet, Vec<u8>, usize)> {
        let mut painter = Painter::new().ok()?;
        let sheet = match std::mem::replace(&mut self.source, Source::Spent) {
            Source::Copied(sheet) => sheet,
            Source::Bundled(page, width) => {
                bundled(&page, width, &|text, font| painter.measure(text, font))?
            }
            Source::Spent => return None,
        };
        let scale = self.width as f64 / sheet.width;
        let rest = ((sheet.scene.height - self.top) * scale).ceil().max(1.);
        let least = if self.top == 0. { MIN_ROWS } else { 1 };
        let height = self.height.min((rest as usize).max(least));
        let view = View {
            width: self.width,
            height,
            scale,
            scroll: self.top,
            focus: None,
        };
        let pixels = painter.render(&sheet.scene, &sheet.images, view).ok()?;
        Some((sheet, pixels, height))
    }
}

/// # Safety
/// One worker exclusively owns the sketch until this returns.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sketch_paint(sketch: *mut Sketch) {
    // SAFETY: The caller hands over the only pointer for this call.
    if let Some(sketch) = unsafe { sketch.as_mut() }
        && sketch.done.is_none()
    {
        sketch.done = sketch.paint();
    }
}

/// # Safety
/// Join painting first. Copy the pixels before freeing the sketch.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sketch_picture(sketch: *const Sketch, out: *mut Picture) -> bool {
    // SAFETY: Both pointers are live and exclusive to the caller.
    let (Some(sketch), Some(out)) = (unsafe { (sketch.as_ref(), out.as_mut()) }) else {
        return false;
    };
    let Some((sheet, pixels, height)) = &sketch.done else {
        return false;
    };
    *out = Picture {
        pixels: pixels.as_ptr(),
        width: sketch.width,
        height: *height,
        page_width: sheet.width,
        page_height: sheet.scene.height,
        top: sketch.top,
    };
    true
}

#[repr(C)]
#[derive(Default)]
pub struct Place {
    /// The nearest CSS row that crosses no line of text.
    pub(super) row: f64,
    /// Visible characters above the requested row.
    pub(super) characters: u64,
}

/// Find a mark's row and the text above it. Both are zero before painting.
///
/// # Safety
/// Join painting first and borrow the live sketch for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sketch_place(sketch: *const Sketch, y: f64) -> Place {
    // SAFETY: The caller joined the worker and keeps the sketch alive.
    let done = unsafe { sketch.as_ref() }.and_then(|s| s.done.as_ref());
    match done {
        Some((sheet, ..)) if y.is_finite() => Place {
            row: sheet.gap(y),
            characters: sheet.characters_above(y) as u64,
        },
        _ => Place::default(),
    }
}

/// # Safety
/// Return the sketch once, after painting and every borrow have ended.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sketch_free(sketch: *mut Sketch) {
    if !sketch.is_null() {
        // SAFETY: The caller is the sole owner of this allocation.
        drop(unsafe { Box::from_raw(sketch) });
    }
}
