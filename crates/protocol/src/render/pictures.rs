//! Pictures by the names a page gives them, each read at most once.
use super::Preamble;
#[cfg(target_arch = "wasm32")]
use super::raster::admission;
use crate::Resource;
use engine::image::{self, Images};
use engine::map::HashMap;
use engine::svg::Drawing;
use std::borrow::Cow;
use std::collections::BTreeMap;

type Attributes = BTreeMap<String, String>;

/// The window of a public page, and the density its pictures should have.
#[derive(Clone, Copy)]
pub(super) struct Fit {
    size: (f64, f64),
    density: f64,
}

impl Fit {
    /// `markup` is the length of the page itself.
    ///
    /// Between a plain and a dense display, since both scans and the raster
    /// must name the same file and only the raster knows its density. Heavy
    /// markup leaves fuel for few pixels, so there plain pictures that can
    /// be shown are better than sharp ones that cannot.
    pub fn new(size: (f64, f64), markup: usize) -> Self {
        let density = if markup > 1_000_000 { 1. } else { 1.5 };
        Self { size, density }
    }
}

/// The address an image element shows. Pages that load pictures by script
/// keep the real address beside an empty one, and no script runs here.
/// Only a public page has a window.
pub(super) fn source(attributes: &Attributes, view: Option<Fit>) -> Option<&str> {
    let get = |name: &str| {
        let value = attributes.get(name)?.trim_ascii();
        (!value.is_empty()).then_some(value)
    };
    let plain = get("src");
    let Some(view) = view else {
        return attributes.get("src").map(String::as_str);
    };
    let real = plain.filter(|src| !src.starts_with("data:"));
    let set = |name| choose(get(name)?, get("sizes"), real, view);
    set("srcset")
        .or(real)
        .or_else(|| get("data-src"))
        .or_else(|| get("data-original"))
        .or_else(|| get("data-lazy-src"))
        .or_else(|| set("data-srcset"))
        .or(plain)
}

/// The smallest candidate that is dense enough, or the largest one.
///
/// A picture several times the size of its place costs its whole area to
/// decode, which one page's fuel cannot pay for often.
fn choose<'a>(
    set: &'a str,
    sizes: Option<&str>,
    plain: Option<&'a str>,
    view: Fit,
) -> Option<&'a str> {
    let mut place = None;
    // The plain address counts at single density unless the set has its own.
    let mut best = plain.map(|src| (1., src));
    for (address, descriptor) in entries(set) {
        let number = |unit: char| descriptor.strip_suffix(unit)?.parse::<f64>().ok();
        let density = if descriptor.is_empty() {
            1.
        } else if let Some(density) = number('x') {
            density
        } else if let Some(width) = number('w') {
            let place = *place.get_or_insert_with(|| {
                // Widths describe every candidate, so the plain address is
                // only for browsers that read no set.
                best = None;
                engine::css::stated_width(sizes.unwrap_or("100vw"), view.size)
            });
            width / place
        } else {
            continue;
        };
        if address.starts_with("data:") || !density.is_finite() || density <= 0. {
            continue;
        }
        let better = |(old, address): (f64, &str)| {
            if density == old {
                plain == Some(address)
            } else if old < view.density {
                density > old
            } else {
                (view.density..old).contains(&density)
            }
        };
        if best.is_none_or(better) {
            best = Some((density, address));
        }
    }
    best.map(|(_, address)| address)
}

/// Addresses of a set with their descriptors, HTML §4.8.4.3.8.
fn entries(mut rest: &str) -> impl Iterator<Item = (&str, &str)> {
    std::iter::from_fn(move || {
        rest = rest.trim_start_matches(|c: char| c.is_ascii_whitespace() || c == ',');
        if rest.is_empty() {
            return None;
        }
        // An address may contain commas, but one at its end closes the entry.
        let end = rest.find(|c: char| c.is_ascii_whitespace());
        let (word, tail) = rest.split_at(end.unwrap_or(rest.len()));
        let address = word.trim_end_matches(',');
        let (descriptor, next) = if address.len() < word.len() {
            ("", tail)
        } else {
            tail.split_once(',').unwrap_or((tail, ""))
        };
        rest = next;
        Some((address, descriptor.trim_ascii()))
    })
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
    /// `markup` is the length of the page itself.
    pub fn new(
        resources: &'a BTreeMap<String, Resource>,
        preamble: Option<&'a Preamble>,
        #[cfg_attr(not(target_arch = "wasm32"), expect(unused_variables))] markup: usize,
    ) -> Self {
        Self {
            resources,
            preamble,
            known: HashMap::default(),
            waiting: HashMap::default(),
            #[cfg(target_arch = "wasm32")]
            admission: match preamble {
                Some(_) => admission::Admission::page(markup),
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

    /// The picture of an image element. A page fetches the candidate that
    /// fitted its first window, which a resize must not make disappear.
    pub fn element(
        &mut self,
        images: &mut Images,
        attributes: &Attributes,
        view: Option<Fit>,
    ) -> Option<usize> {
        let chosen = source(attributes, view).and_then(|name| self.load(images, name));
        if chosen.is_some() || view.is_none() {
            return chosen;
        }
        ["srcset", "data-srcset"]
            .iter()
            .filter_map(|name| attributes.get(*name))
            .flat_map(|set| entries(set))
            .find_map(|(address, _)| self.load(images, address))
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
fn a_picture_is_found_where_pages_leave_its_address() {
    let sized = |pairs: &[(&str, &str)], markup| {
        let attributes = pairs.iter().map(|&(k, v)| (k.into(), v.into())).collect();
        source(&attributes, Some(Fit::new((900., 600.), markup))).map(str::to_owned)
    };
    let pick = |pairs| sized(pairs, 0);
    // A page with heavy markup asks for plain pictures.
    let set = [("srcset", "c 3x, a 1x, b 2x")];
    assert_eq!(sized(&set, 2_000_000).as_deref(), Some("a"));
    let set = [("src", "b"), ("srcset", "a 1x, b 2x")];
    assert_eq!(sized(&set, 2_000_000).as_deref(), Some("a"));
    let empty = "data:image/gif;base64,R0";
    let wide = "s.jpg 300w, m.jpg 640w, l.jpg?a=1,2 1280w, x.jpg 2400w";
    for (pairs, expected) in [
        (&[("src", "a")][..], Some("a")),
        // Dense enough at the least size, whatever the order.
        (&[("src", "a"), ("srcset", "b 2x")], Some("b")),
        (&[("src", "a"), ("srcset", "c 3x, b 2x")], Some("b")),
        (&[("src", "a"), ("srcset", "b 1.2x")], Some("b")),
        (&[("srcset", " b 1x, c 2x")], Some("c")),
        (&[("srcset", "b,c 1x")], Some("b,c")),
        (&[("srcset", "b, c 2x")], Some("c")),
        // Widths are measured against the stated place or the window.
        (&[("src", "a"), ("srcset", wide)], Some("x.jpg")),
        (&[("srcset", wide), ("sizes", "400px")], Some("m.jpg")),
        (
            &[("srcset", wide), ("sizes", "calc(50vw + 10px)")],
            Some("l.jpg?a=1,2"),
        ),
        (
            &[
                ("srcset", wide),
                ("sizes", "(min-width: 1000px) 1000px, 180px"),
            ],
            Some("s.jpg"),
        ),
        (
            &[("srcset", "s 100w, m 200w"), ("sizes", "900px")],
            Some("m"),
        ),
        // Lazy pages keep the real address elsewhere.
        (&[("src", empty), ("data-src", "b")], Some("b")),
        (&[("src", empty), ("srcset", "b 1x")], Some("b")),
        (&[("src", empty)], Some(empty)),
        (&[("src", " ")], None),
        (&[("src", "a"), ("srcset", "b 5q, , c -1x")], Some("a")),
    ] {
        assert_eq!(pick(pairs).as_deref(), expected, "{pairs:?}");
    }
}
