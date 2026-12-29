use super::*;
use engine::styled;

#[test]
fn shorthand_and_longhands_compete_at_their_own_priority() {
    let source = "<style>#x{font-weight:bold!important;font-size:18px}\
        h1{font:italic 20px/125% serif!important}\
        #y{font-size:10px!important;font:700 24px/2 monospace!important;\
            font-style:italic!important}\
        #z{font:italic bold 14px/30px monospace; font:18px Georgia}\
        </style><h1 id=x style='font:12px Menlo;font-size:16px!important'>Release notes</h1>\
        <code id=y style='font-family:Georgia!important;line-height:16px'>cargo test</code>\
        <pre id=z style='text-decoration:underline'>usage</pre>";
    let x = by_id(source, "x");
    assert_eq!(
        x.font,
        Font {
            size: 16.,
            bold: true,
            italic: true,
            face: engine::layout::Typeface::Serif
        }
    );
    assert_eq!(x.computed_line_height(), Px(20.));
    let y = by_id(source, "y");
    assert_eq!(
        y.font,
        Font {
            size: 24.,
            bold: true,
            italic: true,
            face: engine::layout::Typeface::Serif
        }
    );
    assert_eq!(y.line_height, 48.);
    let z = by_id(source, "z");
    assert_eq!(
        z.font,
        Font {
            size: 18.,
            ..Font::default()
        }
    );
    assert_eq!(z.computed_line_height(), Normal);
    assert!(z.underline && z.white_space() == css::WhiteSpace::Pre);
}

#[test]
fn rollback_recovers_element_defaults_without_resetting_unrelated_styles() {
    let source = "<style>body{font-size:20px;line-height:1.5}\
        h2,code{font-size:12px;font-family:Georgia;font-style:italic;font-weight:normal;\
        line-height:10px;text-align:center}</style>\
        <h2 id=x style='font:revert'>Setup</h2>\
        <code id=y style='font:revert-layer'>run</code>";
    for (id, size, bold, mono) in [("x", 30., true, false), ("y", 20., false, true)] {
        let style = by_id(source, id);
        assert_eq!(
            style.font,
            Font {
                size,
                bold,
                face: if mono {
                    engine::layout::Typeface::Mono
                } else {
                    engine::layout::Typeface::Serif
                },
                italic: false
            }
        );
        assert_eq!(style.computed_line_height(), Factor(1.5));
        assert_eq!(style.text_align(), css::TextAlign::Center);
    }
}

#[test]
fn unavailable_query_width_drops_the_whole_shorthand() {
    let source = "<style>code{font-size:12px;line-height:19px;\
        font:italic bold 20px/calc(10cqw) serif!important}</style>\
        <main style='container-type:inline-size;width:300px'><code id=x>build</code>\
        <section style='container-type:inline-size'><code id=y>clean</code></section></main>";
    let x = by_id(source, "x");
    assert_eq!(
        x.font,
        Font {
            size: 20.,
            bold: true,
            italic: true,
            face: engine::layout::Typeface::Serif
        }
    );
    assert_eq!(x.computed_line_height(), Px(30.));
    let y = by_id(source, "y");
    assert_eq!(
        y.font,
        Font {
            size: 12.,
            face: engine::layout::Typeface::Mono,
            ..Font::default()
        }
    );
    assert_eq!(y.computed_line_height(), Px(19.));
}

#[test]
fn heading_and_code_reflow_with_link_targets() {
    let source = b"<style>body,h1,pre{margin:0}h1{font:700 20px/24px serif}\
        pre{font:14px/18px monospace}</style>\
        <h1><a href=intro>Start here</a></h1><pre><a href=usage>run -v</a></pre>";
    let doc = html::parse([&source[..]], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    // Give each ASCII character half an em so the exact-fit heading
    // wraps at the word separator when the column loses one pixel.
    let layout = |width| styled::layout(&doc, &styles, width, &|s, f| s.len() as f64 * f.size / 2.);
    let wide = layout(100.);
    assert_eq!(wide.height, 42.);
    assert_eq!(wide.hit_test(99., 23.), Some(0));
    assert_eq!(wide.hit_test(0., 24.), Some(1));
    let narrow = layout(99.);
    assert_eq!(narrow.links, ["intro", "usage"]);
    assert_eq!(narrow.height, 66.);
    assert_eq!(narrow.hit_test(50., 23.), None);
    assert_eq!(narrow.hit_test(39., 24.), Some(0));
    assert_eq!(narrow.hit_test(40., 24.), None);
    assert_eq!(narrow.hit_test(41., 48.), Some(1));
    assert_eq!(narrow.hit_test(42., 48.), None);
    assert_eq!(narrow.hit_test(0., 66.), None);
    assert!(narrow.runs.last().unwrap().font.is_monospace());
}

#[test]
fn reserved_family_names_only_work_as_quoted_fallbacks() {
    for bad in ["default", "initial", "unset", "revert", "revert-layer"] {
        let source = format!(
            "<style>p{{font-size:14px;font:20px serif, {bad}!important}}\
             b{{font:18px '{bad}', monospace}}</style><p id=x><b id=y>Term</b></p>"
        );
        assert_eq!(by_id(&source, "x").font.size, 14., "{bad}");
        let face = by_id(&source, "y").font;
        assert_eq!(
            (face.size, face.is_monospace(), face.bold),
            (18., true, false)
        );
    }
}
