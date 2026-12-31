//! Check each authored rule against a different fallback and a following declaration.
use engine::{
    css::{self, Computed, Length},
    html::{self, NodeKind},
    layout::{Font, Typeface},
};
use std::collections::HashSet;

const MONO: &str = "url(bundled/fonts/LiberationMono-Regular.ttf)";
const SERIF: &str = "url(bundled/fonts/LiberationSerif-Regular.ttf)";

fn style(source: &str, target: &str) -> Computed {
    let doc = html::parse([source.as_bytes()], None).unwrap();
    css::compute(&doc, &|_| panic!("CSS must not request a resource"))
        .into_iter()
        .find_map(|(id, value)| {
            let NodeKind::Element { attributes, .. } = &doc.get(id)?.kind else {
                return None;
            };
            (attributes.get("id")? == target).then_some(value)
        })
        .unwrap()
}

fn regular(mono: bool) -> Font {
    Font {
        size: 20.,
        face: if mono {
            engine::layout::Typeface::Mono
        } else {
            engine::layout::Typeface::Serif
        },
        ..Font::default()
    }
}

#[test]
fn authored_bundled_faces() {
    let mut seen = HashSet::new();
    let mut failed = 0;
    let mut check = |body: String, face: Option<Font>| {
        assert!(seen.insert(body.clone()));
        let expected = face.unwrap_or_else(|| regular(false));
        let fallback = if face.is_none() || expected.is_monospace() {
            "serif"
        } else {
            "monospace"
        };
        let page = format!(
            "<style>p{{font:20px Book,{fallback}}}@font-face{{{body}}}\
            p{{width:37px}}</style><p id=x><span id=y>1234</span></p>"
        );
        let x = style(&page, "x");
        let y = style(&page, "y");
        if x.font != expected || y.font != expected || x.width() != Length::Px(37.) {
            eprintln!(
                "{body} expected {expected:?}, got {:?} and {:?}",
                x.font, y.font
            );
            failed += 1;
        }
    };

    // The descriptor defaults always request the normal slot. Every file
    // must still select its actual ink, even with a different slant or weight.
    for (name, mono) in [("Serif", false), ("Mono", true)] {
        for (suffix, bold, italic) in [
            ("Regular", false, false),
            ("Bold", true, false),
            ("Italic", false, true),
            ("BoldItalic", true, true),
        ] {
            check(
                format!("font-family:Book;src:url(bundled/fonts/Liberation{name}-{suffix}.ttf)"),
                Some(Font {
                    bold,
                    italic,
                    ..regular(mono)
                }),
            );
        }
    }

    for body in [
        "FONT-FAMILY:'BOOK';SRC:URL( 'bundled/fonts/LiberationMono-Regular.ttf' )",
        "font-family:\"Book\";src:url(\"bundled/fonts/LiberationMono-Regular.ttf\")",
        "font-family:Book;src:$ format('truetype')",
        "src:$ FORMAT(TrueType);font-family:book;",
        "font-family:Book;font-weight:1;src:$",
        "font-family:Book;font-style:normal;src:$;font-weight:599.5",
        "font-family:Book;font-weight:bold;font-style:italic;src:$",
        "font-family:Book;src:$;font-weight:1000",
    ] {
        check(body.replace('$', MONO), Some(regular(true)));
    }

    // An invalid rule must fall through to the list's serif. Unlike a
    // missing definition, an incorrectly admitted rule would select mono.
    for body in [
        "",
        "src:$",
        "font-family:;src:$",
        "font-family:Book,Other;src:$",
    ] {
        check(body.replace('$', MONO), None);
    }
    // A rule that names a font without a file for it here still says that the
    // page brings its own. The nearest face stands in, which is never mono.
    for body in [
        "font-family:Book",
        "font-family:Book;src:",
        "font-family:Book;src:'bundled/fonts/LiberationMono-Regular.ttf'",
        "font-family:Book;src:url(LiberationMono-Regular.ttf)",
        "font-family:Book;src:url(/bundled/fonts/LiberationMono-Regular.ttf)",
        "font-family:Book;src:url(bundled/fonts/../fonts/LiberationMono-Regular.ttf)",
        "font-family:Book;src:url(https://example.invalid/bundled/fonts/LiberationMono-Regular.ttf)",
        "font-family:Book;src:url(file:///bundled/fonts/LiberationMono-Regular.ttf)",
        "font-family:Book;src:url(data:font/ttf,abc)",
        "font-family:Book;src:local('Liberation Mono')",
        "font-family:Book;src:url(bundled/fonts/LiberationMono-Regular.ttf#id)",
        "font-family:Book;src:url(bundled/fonts/LiberationMono-Regular.ttf?v)",
        "font-family:Book;src:url(bundled/fonts/liberationmono-regular.ttf)",
        "font-family:Book;src:url(bundled/fonts/LiberationSans-Regular.ttf)",
        "font-family:Book;src:$ format('woff2')",
        "font-family:Book;src:$ format('truetype') tech(variations)",
        "font-family:Book;src:$,local(Book)",
        "font-family:Book;src:$ !important",
        "font-family:Book;src:$;src:$",
        "font-family:Book;src:$;font-family:Book",
        "font-family:Book;src:$;font-style:oblique",
        "font-family:Book;src:$;font-style:inherit",
        "font-family:Book;src:$;font-weight:0",
        "font-family:Book;src:$;font-weight:1001",
        "font-family:Book;src:$;font-weight:400 700",
        "font-family:Book;src:$;font-weight:bolder",
        "font-family:Book;src:$;unicode-range:U+30-39",
        "font-family:Book;src:$;broken",
    ] {
        let sans = Font {
            face: Typeface::Sans,
            ..regular(false)
        };
        check(body.replace('$', MONO), Some(sans));
    }
    println!(
        "Local bundled faces selected=48 passed={} failed={failed} skipped=0",
        seen.len() - failed
    );
    assert_eq!((seen.len(), failed), (48, 0));
}

#[path = "bundled_faces/controls.rs"]
mod controls;
