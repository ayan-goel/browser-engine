use super::*;
use engine::{
    image::Images,
    paint::{Painter, View},
    styled,
};

#[test]
fn requested_traits_survive_fallback_and_reselect_on_descendants() {
    let source = format!(
        "<style>\
        @font-face{{font-family:Book Face;src:{MONO};font-style:italic}}\
        @font-face{{font-family:'Book Face';src:{SERIF};font-weight:600}}\
        div{{font:italic 700 20px 'book face',serif}}\
        </style><div id=x><span id=y style='font-style:normal'></span>\
        <span id=z style='font-family:serif'></span>\
        <code id=a style='font:revert'></code></div>"
    );
    // Match the slant first. Neither file's physical traits should
    // replace the bold italic request inherited by the two children.
    assert_eq!(style(&source, "x").font, regular(true));
    assert_eq!(style(&source, "y").font, regular(false));
    let emphasis = Font {
        bold: true,
        italic: true,
        ..regular(false)
    };
    assert_eq!(style(&source, "z").font, emphasis);
    assert_eq!(
        style(&source, "a").font,
        Font {
            face: engine::layout::Typeface::Mono,
            ..emphasis
        }
    );
}

#[test]
fn order_fallback_and_priority_use_the_final_request() {
    let source = format!(
        "<style>\
        div{{font-family:Missing,Ledger,serif;font-size:20px}}\
        #b{{font-weight:600!important}}\
        @font-face{{font-family:Ledger;src:{SERIF}}}\
        @font-face{{font-family:Ledger;src:{SERIF};font-weight:bold}}\
        @font-face{{font-family:Ledger;src:{MONO};font-weight:599.5}}\
        @font-face{{font-family:Ledger;src:{SERIF};font-style:invalid}}\
        </style><div id=a><span id=b style='font:20px Ledger'></span>\
        <span id=c style='font-family:serif,Ledger'></span>\
        <span id=d style='font:10px Ledger,'></span></div>"
    );
    for (id, mono) in [("a", true), ("b", false), ("c", false), ("d", true)] {
        assert_eq!(style(&source, id).font, regular(mono), "{id}");
    }
}

#[test]
fn only_active_author_sheets_contribute_and_nothing_survives_resize() {
    let source = format!(
        "<link rel=stylesheet href=theme><link rel=stylesheet href=gone>\
        <link rel=stylesheet disabled href=skip><link rel=stylesheet integrity=sha256-AAAA href=skip>\
        <style media=print>@font-face{{font-family:Book;src:{MONO}}}</style>\
        <style>@media(min-width:80px){{@font-face{{font-family:Book;src:{MONO}}}}}</style>\
        <p style='font-family:Book,monospace'>1234</p>"
    );
    let doc = html::parse([source.as_bytes()], None).unwrap();
    let sheet = format!("@font-face{{font-family:Book;src:{SERIF}}}");
    for (width, blocked, mono) in [
        (79., false, false),
        (80., false, true),
        (80., true, false),
        (79., false, false),
    ] {
        let calls = std::cell::RefCell::new(Vec::new());
        let (styles, depends) = css::compute_for_width(
            &doc,
            &|href| {
                calls.borrow_mut().push(href.to_owned());
                (href == "theme").then_some(sheet.as_str())
            },
            css::InlinePolicy {
                block_elements: blocked,
                block_attributes: false,
                ..Default::default()
            },
            width,
        );
        assert_eq!(calls.into_inner(), ["theme", "gone"]);
        assert_eq!(depends, !blocked);
        let scene = styled::layout(&doc, &styles, width, &|_, _| 10.);
        assert_eq!(scene.runs[0].font.is_monospace(), mono);
    }
}

#[test]
fn exact_face_budgets_preserve_earlier_bindings() {
    for bytes in [127, 128, 129] {
        let alias = "x".repeat(bytes);
        let page = format!(
            "<style>@font-face{{font-family:{alias};src:{MONO}}}p{{font-family:{alias},serif}}</style><p id=x>"
        );
        assert_eq!(style(&page, "x").font.is_monospace(), bytes <= 128);
    }
    for bytes in [1023, 1024, 1025] {
        let body = format!("font-family:Book;src:{MONO}");
        let page = format!(
            "<style>@font-face{{{body:bytes$}}}p{{font-family:Book,serif}}</style><p id=x>"
        );
        assert_eq!(style(&page, "x").font.is_monospace(), bytes <= 1024);
    }
    let mut page = String::from("<style>");
    for i in 1..=65 {
        page.push_str(&format!("@font-face{{font-family:f{i};src:{MONO}}}"));
    }
    page.push_str(&format!("@font-face{{font-family:f1;src:{SERIF}}}</style>"));
    for i in [1, 63, 64, 65] {
        let source = format!("{page}<p id=x style='font-family:f{i},serif'>");
        assert_eq!(
            style(&source, "x").font.is_monospace(),
            matches!(i, 63 | 64)
        );
    }
}

#[test]
fn pinned_digits_change_wrap_hits_and_actual_ink() {
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let view = View {
        width: 44,
        height: 48,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let mut render = |family: &str| {
        let source = format!(
            "<style>@font-face{{font-family:Book;src:{MONO}}}\
            body{{margin:0;font:20px/24px {family};overflow-wrap:anywhere}}\
            </style><a href=read>1234</a>"
        );
        let doc = html::parse([source.as_bytes()], None).unwrap();
        let styles = css::compute(&doc, &|_| None);
        let scene = styled::layout(&doc, &styles, 44., &painter.line_measure());
        let pixels = painter.render(&scene, &images, view).unwrap();
        (scene, pixels)
    };
    let (serif, plain) = render("Missing,serif");
    let (book, ink) = render("Book,serif");
    let (mono, reference) = render("monospace");
    assert!(book == mono && ink == reference && ink != plain);
    assert_eq!((serif.height, serif.runs[0].width), (24., 40.));
    assert_eq!((book.height, book.runs.len()), (48., 2));
    assert_eq!(book.runs[0].width, 3. * 20. * 1229. / 2048.);
    assert_eq!(book.hit_test(4., 36.), Some(0));
    assert_eq!(serif.hit_test(4., 36.), None);
}

#[test]
fn builtins_and_non_sheet_contexts_cannot_be_rebound() {
    for name in ["Georgia", "serif", "sans-serif", "system-ui"] {
        let source = format!(
            "<style>@font-face{{font-family:{name};src:{MONO}}}</style>\
            <p id=x style='font-family:{name},serif'>"
        );
        assert!(!style(&source, "x").font.is_monospace(), "{name}");
    }
    for prefix in ["@font-face invalid", "@/**/font-face", "@unknown"] {
        let page = format!(
            "<style>{prefix}{{font-family:Book;src:{MONO}}}</style>\
            <p id=x style='@font-face{{font-family:Book;src:{MONO}}}font-family:Book,serif'>"
        );
        assert!(!style(&page, "x").font.is_monospace());
    }
}
