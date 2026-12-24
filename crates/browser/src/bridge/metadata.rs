use crate::reader::Snapshot;
use engine::layout::{Paint, Rect};
use std::ffi::{CString, c_char};
use std::ptr;

#[repr(C)]
pub struct Header {
    version: u32,
    pub generation: u64,
    url: *const c_char,
    pub title: *const c_char,
    error: *const c_char,
    scroll: f64,
    zoom: f64,
    height: f64,
    focus: usize,
    links: *const *const c_char,
    link_count: usize,
    rows: *const Row,
    pub run_count: usize,
    items: *const Fragment,
    item_count: usize,
    pub can_back: bool,
    can_forward: bool,
    pub pending: *const c_char,
    pub failed_address: *const c_char,
    pub retry: u64,
}

#[repr(C)]
struct Row {
    text: *const c_char,
    bounds: Bounds,
    link: usize,
    generated: bool,
}

#[repr(C)]
struct Fragment {
    visible: Bounds,
    run: usize,
    link: usize,
    shift_y: f64,
    stretch: f64,
}

#[repr(C)]
struct Bounds {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl From<Rect> for Bounds {
    fn from(r: Rect) -> Self {
        Self {
            x: r.x,
            y: r.y,
            width: r.width,
            height: r.height,
        }
    }
}

// Header is first so the C client can return its address without knowing
// Rust's collection layout. Pointers borrow immutable heap allocations.
#[repr(C)]
pub(super) struct Metadata {
    header: Header,
    strings: Vec<CString>,
    links: Vec<*const c_char>,
    rows: Vec<Row>,
    items: Vec<Fragment>,
}

impl Metadata {
    pub fn allocate(
        frame: Snapshot<'_>,
        generation: u64,
        pending: Option<&str>,
    ) -> Option<*mut Header> {
        let mut strings = Vec::new();
        let mut string = |s: &str| {
            let c = CString::new(s).ok()?;
            let address = c.as_ptr();
            strings.push(c);
            Some(address)
        };
        // Use one-based indices at the ABI so zero can represent absence
        // on hosts whose native integers have different signedness.
        let index = |i: Option<usize>| i.map_or(0, |n| n + 1);
        let mut rows = Vec::with_capacity(frame.scene.runs.len());
        for run in &frame.scene.runs {
            rows.push(Row {
                text: string(&run.text)?,
                bounds: run.bounds().into(),
                link: index(run.link),
                generated: run.generated(),
            });
        }
        let items: Vec<_> = frame
            .scene
            .items
            .iter()
            .enumerate()
            .map(|(position, item)| Fragment {
                // Preserve document bounds for reading order. The overlay
                // adds only the displacement exempted from normal scroll.
                shift_y: frame.scroll - frame.scene.item_scroll(position, frame.scroll),
                stretch: match item.paint {
                    Paint::StretchedText { stretch, .. } => stretch,
                    _ => 1.,
                },
                visible: item.visible().into(),
                run: if let Paint::Text { run, .. } | Paint::StretchedText { run, .. } = item.paint
                {
                    run + 1
                } else {
                    0
                },
                link: index(item.link),
            })
            .collect();
        let links = frame
            .scene
            .links
            .iter()
            .map(|link| string(link))
            .collect::<Option<Vec<_>>>()?;
        let header = Header {
            version: 5,
            generation,
            url: string(frame.url)?,
            title: string(frame.title)?,
            error: match frame.error {
                Some(error) => string(error)?,
                None => ptr::null(),
            },
            scroll: frame.scroll,
            zoom: frame.zoom,
            height: frame.scene.height,
            focus: index(frame.focus),
            links: links.as_ptr(),
            link_count: frame.scene.links.len(),
            rows: rows.as_ptr(),
            run_count: rows.len(),
            items: items.as_ptr(),
            item_count: items.len(),
            can_back: frame.can_back,
            can_forward: frame.can_forward,
            failed_address: match frame.failed_address {
                Some(label) => string(label)?,
                None => ptr::null(),
            },
            retry: frame.retry,
            pending: match pending {
                Some(label) => string(label)?,
                None => ptr::null(),
            },
        };
        Some(
            Box::into_raw(Box::new(Self {
                header,
                strings,
                links,
                rows,
                items,
            }))
            .cast(),
        )
    }
}

#[cfg(test)]
mod projection;
