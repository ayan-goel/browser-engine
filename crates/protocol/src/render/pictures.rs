//! Pictures by the names a page gives them, each read at most once.
use super::Preamble;
#[cfg(target_arch = "wasm32")]
use super::raster::admission;
use crate::Resource;
use engine::image::{self, Images};
use engine::svg::Drawing;
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};

type Attributes = BTreeMap<String, String>;

/// The address an image element shows. Pages that load pictures by script
/// keep the real address beside an empty one, and no script runs here.
pub(super) fn source(attributes: &Attributes, page: bool) -> Option<&str> {
    let get = |name: &str| {
        let value = attributes.get(name)?.trim_ascii();
        (!value.is_empty()).then_some(value)
    };
    let plain = get("src");
    if !page {
        return attributes.get("src").map(String::as_str);
    }
    if let Some(src) = plain.filter(|src| !src.starts_with("data:")) {
        return Some(src);
    }
    let set = |name| {
        let first = get(name)?.split_ascii_whitespace().next()?;
        Some(first.trim_end_matches(','))
    };
    get("data-src")
        .or_else(|| get("data-original"))
        .or_else(|| get("data-lazy-src"))
        .or_else(|| set("srcset"))
        .or_else(|| set("data-srcset"))
        .or(plain)
}

pub(super) struct Pictures<'a> {
    resources: &'a BTreeMap<String, Resource>,
    preamble: Option<&'a Preamble>,
    /// Failures as well as successes, so no name costs two attempts.
    known: HashMap<String, Option<usize>>,
    /// Encoded pictures of a page that hold a place until they are in view.
    waiting: HashMap<usize, Cow<'a, [u8]>>,
    // Only the import-free guest runs under a fuel ceiling. The native
    // fixture worker still exercises the full image store.
    #[cfg(target_arch = "wasm32")]
    admission: admission::Admission,
}

impl<'a> Pictures<'a> {
    pub fn new(resources: &'a BTreeMap<String, Resource>, preamble: Option<&'a Preamble>) -> Self {
        Self {
            resources,
            preamble,
            known: HashMap::new(),
            waiting: HashMap::new(),
            #[cfg(target_arch = "wasm32")]
            admission: match preamble {
                Some(_) => admission::Admission::page(),
                None => Default::default(),
            },
        }
    }

    pub fn load(&mut self, images: &mut Images, name: &str) -> Option<usize> {
        if self.preamble.is_some()
            && name
                .get(..5)
                .is_some_and(|s| s.eq_ignore_ascii_case("data:"))
        {
            if let Some(index) = self.known.get(name) {
                return *index;
            }
            let index = image::inline(name).and_then(|bytes| self.read(images, bytes.into()));
            self.known.insert(name.into(), index);
            return index;
        }
        let name = match self.preamble {
            Some(preamble) => preamble.name(name),
            None => name.to_owned(),
        };
        if let Some(index) = self.known.get(&name) {
            return *index;
        }
        let Resource::Image(bytes) = self.resources.get(&name)? else {
            return None;
        };
        let index = self.read(images, bytes.as_slice().into());
        self.known.insert(name, index);
        index
    }

    fn read(&mut self, images: &mut Images, bytes: Cow<'a, [u8]>) -> Option<usize> {
        if self.preamble.is_some() {
            // A drawing has no signature, so it is what nothing else claims.
            let Some(size) = image::measure(&bytes) else {
                return images.insert_drawing(Drawing::file(&bytes)?);
            };
            let index = images.expect(size)?;
            self.waiting.insert(index, bytes);
            return Some(index);
        }
        #[cfg(target_arch = "wasm32")]
        return self.admission.decode(images, &bytes);
        #[cfg(not(target_arch = "wasm32"))]
        images.decode(&bytes).ok()
    }

    /// Decode the pictures that this band shows. The rest keep their places.
    pub fn reveal(&mut self, images: &mut Images, wanted: &[usize]) {
        for index in wanted {
            let Some(bytes) = self.waiting.remove(index) else {
                continue;
            };
            #[cfg(target_arch = "wasm32")]
            self.admission.fulfill(images, *index, &bytes);
            #[cfg(not(target_arch = "wasm32"))]
            let _ = images.fulfill(*index, &bytes, |_, _| true);
        }
    }
}

#[cfg(test)]
#[test]
fn a_picture_is_found_where_lazy_pages_leave_its_address() {
    let pick = |pairs: &[(&str, &str)]| {
        let attributes = pairs.iter().map(|&(k, v)| (k.into(), v.into())).collect();
        source(&attributes, true).map(str::to_owned)
    };
    let empty = "data:image/gif;base64,R0";
    assert_eq!(
        pick(&[("src", "a"), ("srcset", "b 2x")]).as_deref(),
        Some("a")
    );
    assert_eq!(
        pick(&[("src", empty), ("data-src", "b")]).as_deref(),
        Some("b")
    );
    assert_eq!(pick(&[("srcset", " b 1x, c 2x")]).as_deref(), Some("b"));
    assert_eq!(pick(&[("src", empty)]).as_deref(), Some(empty));
    assert_eq!(pick(&[("src", " ")]), None);
}
