//! Exercise temporary points inside floats, then fixed and scrolling siblings.
#[path = "../crates/engine/examples/viewport-alloc/counter.rs"]
mod counter;

use engine::layout::{Item, Scene};
use engine::paint::{Painter, View};
use engine::{css, html, styled};
use std::io::{Write, stdout};

fn main() {
    let page = format!(
        "<style>body{{margin:0}}section{{height:32px}}div{{float:right;width:80px;height:32px}}\
         a{{display:block;width:20px;height:16px;position:absolute;background:red}}\
         b{{position:fixed;width:60px;height:24px;background:blue}}\
         i{{float:right;width:10px;height:8px;background:green}}</style>{}",
        "<section><div><b><a href=inner></a><i></i></b>\
         <a href=outer style='float:left'></a></div></section>"
            .repeat(32)
    );
    let mode = std::env::args().nth(1).unwrap();
    if mode == "html" {
        print!("{page}");
        return;
    }
    let doc = html::parse([page.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let mut painter = Painter::new().unwrap();
    let mut out = stdout().lock();
    for width in [1024_u16, 320] {
        let layout = || styled::layout(&doc, &styles, f64::from(width), &painter.line_measure());
        let expected = layout();
        let (scene, counts) = counter::measure(layout);
        assert_eq!(scene, expected);
        assert_eq!(scene.links.len(), 64);
        assert_eq!(scene.height, 1024.);
        for pair in 0..32 {
            assert!(scene.link_scroll_target(pair * 2).is_none());
            assert!(scene.link_scroll_target(pair * 2 + 1).is_some());
        }
        if mode == "counts" {
            writeln!(
                out,
                "{width} {} {} {} {}",
                counts.calls,
                counts.bytes,
                size_of::<Scene>(),
                size_of::<Item>()
            )
            .unwrap();
            continue;
        }
        assert_eq!(mode, "compare");
        writeln!(out, "{scene:?}").unwrap();
        for scroll in [0., 16.5, 65.] {
            let view = View {
                width: usize::from(width),
                height: 96,
                scale: 1.,
                scroll,
                focus: None,
            };
            let pixels = painter.render(&scene, &Default::default(), view).unwrap();
            out.write_all(&pixels).unwrap();
            // Include every CSS pixel center in the band, even uncovered areas.
            for y in 0..96 {
                for x in 0..width {
                    let link =
                        scene.hit_test_scrolled(f64::from(x) + 0.5, f64::from(y) + 0.5, scroll);
                    let byte = link.map_or(0, |index| u8::try_from(index + 1).unwrap());
                    out.write_all(&[byte]).unwrap();
                }
            }
        }
    }
}
