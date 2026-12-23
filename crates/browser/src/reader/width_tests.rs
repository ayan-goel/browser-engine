use super::navigation::prepare::Load;
use super::*;
use crate::history::Navigation;
use crate::site::{COLOR, GUIDE, HOME};
use engine::layout::Paint;
use engine::paint::{Painter, View};

const LINKS: &[u8] = br#"
    <link rel="stylesheet" href="color.css">
    <style>
        a { display:block; height:25px; background:blue }
        .wide { display:none }
        @media screen and (min-width: 400px) {
            .narrow { display:none }
            .wide { display:block }
        }
    </style>
    <a class="narrow" href="index.html"></a>
    <div class="wide">
        <a href="guide.html" style="height:35px"></a>
        <img src="pattern.png" alt="unexpected"><img src="./pattern.png"><img src="color.css" alt="fallback">
    </div>"#;

fn measure(text: &str, _: Font) -> f64 {
    // Keep fallback text geometry independent of host fonts.
    text.len() as f64 * 8.
}

fn dispatch(reader: &mut Reader, html: &'static [u8]) -> Load {
    // Substitute only the markup. Styles and pictures still require the
    // compiled color document's exact resource names and roles.
    let mut page = Page::home().destination(COLOR).unwrap();
    page.html = html;
    let ticket = reader.provision(Navigation::append(page)).unwrap();
    reader.dispatch(ticket, None).unwrap()
}

fn open(width: f64, html: &'static [u8]) -> Reader {
    let mut reader = Reader::new().unwrap();
    reader.event("resize", width, 240., &measure);
    let completion = dispatch(&mut reader, html).prepare(&measure).unwrap();
    assert!(reader.commit(completion, &measure));
    reader
}

fn assert_wide(reader: &Reader) {
    let scene = &reader.scene;
    assert_eq!(scene.links, ["guide.html"]);
    assert_eq!(scene.hit_test(0., 34.), Some(0));
    assert_eq!(scene.hit_test(0., 35.), None);
    let indices: Vec<_> = scene
        .items
        .iter()
        .filter_map(|item| match item.paint {
            Paint::Image { index } => Some(index),
            _ => None,
        })
        .collect();
    assert_eq!(indices, [0, 0]);
    assert_eq!(reader.images().get(0).unwrap().width, 120);
    assert!(reader.images().get(1).is_none());
    assert_eq!(scene.runs.len(), 1);
    assert_eq!(scene.runs[0].text, "fallback");

    // Sample the first PNG stripe ten CSS pixels below the 35 px link.
    let view = View {
        width: 1,
        height: 46,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let frame = Painter::new()
        .unwrap()
        .render(scene, reader.images(), view)
        .unwrap();
    assert_eq!(frame[45 * 4..], [239, 106, 68, 255]);
}

#[test]
fn resize_reveals_images_and_retires_a_reused_link_index() {
    let mut reader = open(399.75, LINKS);
    let document = reader.document();
    assert_eq!(reader.scene.links, ["index.html"]);
    assert_eq!(reader.scene.hit_test(0., 24.), Some(0));
    assert_eq!(reader.scene.hit_test(0., 25.), None);
    reader.event("next", 0., 0., &measure);
    reader.event("resize", 399.75, 250., &measure);
    assert_eq!(reader.snapshot().focus, Some(0));

    reader.event("resize", 400., 250., &measure);
    assert_wide(&reader);
    assert_eq!(reader.scene, open(400., LINKS).scene);
    assert_eq!(reader.snapshot().focus, None);
    reader.event("activate", 0., 0., &measure);
    assert_eq!(reader.document(), document);
    let pixels = reader.images().get(0).unwrap().rgba.as_ptr();
    reader.event("next", 0., 0., &measure);
    assert_eq!(reader.snapshot().focus, Some(0));
    reader.event("zoom-in", 0., 0., &measure);
    assert_eq!(reader.scene, open(400. / 1.1, LINKS).scene);
    assert_eq!(reader.scene.links, ["index.html"]);
    assert!(reader.scene.runs.is_empty());
    assert!(
        !reader
            .scene
            .items
            .iter()
            .any(|item| matches!(item.paint, Paint::Image { .. }))
    );
    reader.event("activate", 0., 0., &measure);
    assert_eq!(reader.snapshot().url, COLOR);
    reader.event("zoom-reset", 0., 0., &measure);
    assert_wide(&reader);
    assert_eq!(reader.images().get(0).unwrap().rgba.as_ptr(), pixels);
    assert_eq!(reader.navigation_counts(), (1, 1));
    reader.event("click", 1., 34., &measure);
    assert_eq!(reader.snapshot().url, GUIDE);
}

#[test]
fn commit_rechecks_logical_width_and_ignores_cancelled_results() {
    for stop in [true, false] {
        let mut reader = Reader::new().unwrap();
        reader.event("resize", 320., 240., &measure);
        let job = dispatch(&mut reader, LINKS);
        let result = job.prepare(&measure).unwrap();
        reader.event("resize", 460., 240., &measure);
        reader.event("zoom-in", 0., 0., &measure);
        if stop {
            reader.event("stop", 0., 0., &measure);
            assert!(!reader.commit(result, &|_, _| panic!("stale layout")));
            assert_eq!(reader.snapshot().url, HOME);
            assert_eq!(reader.navigation_counts(), (1, 0));
        } else {
            assert!(reader.commit(result, &measure));
            assert_wide(&reader);
            assert_eq!(reader.scene, open(460. / 1.1, LINKS).scene);
            assert_eq!(reader.navigation_counts(), (1, 1));
        }
    }
}

#[test]
fn zoom_during_preparation_can_remove_the_only_link() {
    let html = b"<style>@media (max-width: 390px) { a { display:none } }</style>\
        <a href=guide.html>guide</a>";
    let mut reader = Reader::new().unwrap();
    reader.event("resize", 400., 240., &measure);
    let job = dispatch(&mut reader, html);
    reader.event("zoom-in", 0., 0., &measure);
    assert!(reader.commit(job.prepare(&measure).unwrap(), &measure));
    assert!(reader.scene.links.is_empty());
    reader.event("zoom-reset", 0., 0., &measure);
    reader.event("next", 0., 0., &measure);
    assert_eq!(reader.snapshot().focus, Some(0));
    reader.event("zoom-in", 0., 0., &measure);
    assert_eq!(reader.snapshot().focus, None);
    assert!(reader.scene.links.is_empty());
    reader.event("zoom-reset", 0., 0., &measure);
    reader.event("activate", 0., 0., &measure);
    assert_eq!(reader.snapshot().url, COLOR);
}

#[test]
fn alternate_markup_under_a_bundled_name_stays_out_of_traversal_storage() {
    let mut reader = open(320., LINKS);
    reader.event("open:guide.html", 0., 0., &measure);
    assert!(reader.previous.is_none());
    reader.event("resize", 460., 240., &measure);
    reader.event("back", 0., 0., &measure);
    assert_wide(&reader);
    reader.event("resize", 320., 240., &measure);
    assert_eq!(reader.scene, open(320., LINKS).scene);
}
