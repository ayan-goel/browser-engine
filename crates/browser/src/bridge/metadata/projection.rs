use super::*;
use engine::{css, html, styled};

#[test]
fn fragments_follow_their_own_layer_and_horizontal_glyph_scale() {
    let html = b"<body style='margin:0;font:10px/10px serif'>\
        <div style='height:10px'>A</div><section style='height:60px'>\
        <div style='position:sticky;top:2px'>B</div></section>\
        <div style='position:fixed'>C</div>\
        <div style='transform:scaleX(2);width:10px'>D</div></body>";
    let doc = html::parse([html.as_slice()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let scene = styled::layout(&doc, &styles, 120., &|_, _| 8.);
    let reader = crate::reader::Reader::new().unwrap();
    for (scroll, held) in [(0., 0.), (18.5, 10.5), (90., 50.)] {
        let snapshot = Snapshot {
            scene: &scene,
            scroll,
            ..reader.snapshot()
        };
        let ptr = Metadata::allocate(snapshot, 3, None).unwrap();
        // SAFETY: Metadata owns the header at offset zero. Reclaim the
        // allocation exactly once after the fixture transfers ownership.
        let data = unsafe { Box::from_raw(ptr.cast::<Metadata>()) };
        assert_eq!(data.header.version, 5);
        let mut checked = 0;
        for fragment in data.items.iter().filter(|f| f.run > 0) {
            let run = &scene.runs[fragment.run - 1];
            let expected = match run.text.as_str() {
                "A" => (0., 1.),
                "B" => (held, 1.),
                "C" => (scroll, 1.),
                "D" => (0., 2.),
                _ => panic!("unexpected text"),
            };
            assert_eq!(
                (fragment.shift_y, fragment.stretch),
                expected,
                "{}",
                run.text
            );
            checked += 1;
        }
        assert_eq!(checked, 4);
    }
}

#[test]
fn rows_mark_only_the_text_that_a_style_rule_supplied() {
    let html = b"<style>a::before{content:'<'}a::after{content:'>'}</style>\
        <a href=x>\xc3\xa9<b>b</b></a>";
    let doc = html::parse([html.as_slice()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let scene = styled::layout(&doc, &styles, 120., &|_, _| 8.);
    let reader = crate::reader::Reader::new().unwrap();
    let snapshot = Snapshot {
        scene: &scene,
        ..reader.snapshot()
    };
    let ptr = Metadata::allocate(snapshot, 3, None).unwrap();
    // SAFETY: Metadata owns the header at offset zero. Reclaim the
    // allocation exactly once after the fixture transfers ownership.
    let data = unsafe { Box::from_raw(ptr.cast::<Metadata>()) };
    let rows: Vec<_> = data.rows.iter().zip(&scene.runs).collect();
    let marks: Vec<_> = rows
        .iter()
        .map(|(row, run)| (run.text.as_str(), row.generated, row.link))
        .collect();
    assert_eq!(
        marks,
        [
            ("<", true, 1),
            ("é", false, 1),
            ("b", false, 1),
            (">", true, 1)
        ]
    );
}
