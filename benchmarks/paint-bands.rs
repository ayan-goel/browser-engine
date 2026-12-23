#![deny(unsafe_code)]

#[allow(unsafe_code)]
#[path = "../crates/engine/examples/viewport-alloc/counter.rs"]
mod counter;

use engine::image::Images;
use engine::layout::{Item, Paint, Rect, Scene};
use engine::paint::{PaintError, Painter, View};
use std::io::Write;

fn scene() -> Scene {
    let mut scene = Scene::default();
    // Alternate near and far layers in both directions. A sorted-row shortcut
    // would miss later ink. Visible layers overlap with different colors.
    for i in 0..8192 {
        let bounds = Rect {
            x: (i % 23) as f64 - 3.25,
            y: [100000., 24.25, -500., 26.][i % 4],
            width: 7.75,
            height: 6.5,
        };
        let clip = match i % 3 {
            0 => None,
            1 => Some(Rect {
                x: 2.5,
                width: 11.25,
                ..bounds
            }),
            _ => Some(Rect {
                width: 0.,
                ..bounds
            }),
        };
        scene.items.push(Item {
            bounds,
            clip,
            link: None,
            paint: Paint::Fill {
                color: (i as u32) << 16 | 0x7755,
            },
        });
    }
    scene
}

fn main() {
    let mut scene = scene();
    let images = Images::default();
    let mut painter = Painter::new().unwrap();
    let mut out = std::io::stdout().lock();
    let mut view = View {
        width: 32,
        height: 48,
        scale: 1.5,
        scroll: 3.75,
        focus: None,
    };
    for case in [
        "mixed",
        "reversed",
        "unclipped",
        "empty clips",
        "empty list",
    ] {
        match case {
            "reversed" => scene.items.reverse(),
            "unclipped" => {
                for item in &mut scene.items {
                    item.clip = None;
                }
                view.scale = 1.25;
                view.scroll = 5.5;
            }
            "empty clips" => {
                for item in &mut scene.items {
                    item.clip = Some(Rect::default());
                }
            }
            "empty list" => scene.items.clear(),
            _ => {}
        }
        let mut checks = 0;
        let (result, requests) = counter::measure(|| {
            painter.render_with_cancel(&scene, &images, view, || {
                checks += 1;
                false
            })
        });
        let pixels = result.unwrap();
        assert_eq!(checks, scene.items.len() + 2);
        assert_eq!(requests.calls, 1);
        assert_eq!(requests.bytes, 32 * 48 * 4);
        assert_eq!(pixels.len(), requests.bytes);
        assert_eq!(pixels.iter().all(|&x| x == 255), case.starts_with("empty"));
        out.write_all(&pixels).unwrap();
        let explicit = scene.items.iter().filter(|i| i.clip.is_some()).count();
        eprintln!("{case}: {checks} checks, {explicit} clips, {requests:?}");

        // A stop at the last checkpoint must throw away every prior write.
        let mut remaining = checks;
        assert_eq!(
            painter.render_with_cancel(&scene, &images, view, || {
                remaining -= 1;
                remaining == 0
            }),
            Err(PaintError::Cancelled)
        );
        let band = View { height: 8, ..view };
        for top in [40, 8, 24, 16, 32, 0] {
            let part = painter.render_window(&scene, &images, band, top).unwrap();
            assert_eq!(part, &pixels[top * 128..(top + 8) * 128]);
            out.write_all(&part).unwrap();
        }
    }
}
