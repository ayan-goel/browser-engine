use super::*;
use placement::append;

fn child(count: usize) -> Scene {
    let mut scene = Scene {
        height: 20.,
        ..Scene::default()
    };
    for i in 0..count {
        let run = Run {
            text: i.to_string(),
            x: 10. * i as f64,
            y: 2.,
            width: 10.,
            height: 18.,
            font: Font::default(),
            link: Some(i),
            effect: None,
        };
        scene.items.push(Item {
            bounds: run.bounds(),
            clip: Some(Rect {
                width: 5.,
                ..run.bounds()
            }),
            link: run.link,
            paint: Paint::Text {
                run: i,
                color: None,
                underline: true,
            },
        });
        scene.runs.push(run);
    }
    scene
}

#[test]
fn empty_parent_reuses_both_child_buffers_even_after_translation() {
    for (x, y) in [(0., 0.), (3., -2.)] {
        let inner = child(64);
        // Compare live buffer identities without dereferencing them. Copying
        // into fresh storage at each depth would multiply requests by depth.
        let runs = inner.runs.as_ptr();
        let items = inner.items.as_ptr();
        let mut parent = Scene::default();
        append(&mut parent, inner, x, y);
        assert_eq!(parent.runs.as_ptr(), runs);
        assert_eq!(parent.items.as_ptr(), items);
        assert_eq!(parent.runs[63].x, 630. + x);
        assert_eq!(parent.items[63].clip.unwrap().y, 2. + y);
    }
}

#[test]
fn nested_offsets_keep_clips_run_indices_and_final_anchor_coordinates() {
    for (before, inside) in [(1, 8), (3, 3), (7, 2)] {
        let mut parent = child(before);
        parent.links = (0..8).map(|n| n.to_string()).collect();
        // An inline ID can reserve a provisional parent coordinate before
        // its final wrapped position arrives in the child.
        parent.anchors.insert("key".into(), 0.);
        let mut inner = child(inside);
        inner.anchors.insert("key".into(), 4.);
        inner.anchors.insert("other".into(), 6.);
        append(&mut parent, inner, 100.5, -3.);
        let mut outer = child(1);
        outer.links.clone_from(&parent.links);
        append(&mut outer, parent, -0.25, 32.);
        assert_eq!(outer.height, 52.);
        assert_eq!(outer.anchors["key"], 33.);
        assert_eq!(outer.anchors["other"], 35.);
        assert_eq!(outer.links[7], "7");
        for (index, item) in outer.items.iter().enumerate() {
            let Paint::Text { run, .. } = item.paint else {
                panic!("expected text")
            };
            assert_eq!(run, index);
            assert_eq!(outer.runs[run].bounds(), item.bounds);
        }
        assert_eq!(outer.hit_test(100.25, 31.), Some(0));
        assert_eq!(outer.hit_test(105.25, 31.), None);
        assert_eq!(outer.hit_test(110.25, 31.), Some(1));
    }
}

#[test]
#[cfg(target_pointer_width = "64")]
fn scene_storage_fits_one_placement_vector_and_tag() {
    // A suspended nested layout embeds Scene by value. Allow four words
    // beyond the 104-byte ordinary fields on the 64-bit fixture hosts.
    let bytes = size_of::<Scene>();
    eprintln!(
        "Scene {bytes}, Flow {}, Suspended {}, Item {}, Origin {}",
        size_of::<Flow>(),
        size_of::<Suspended>(),
        size_of::<Item>(),
        size_of::<crate::layout::Origin>()
    );
    assert!(bytes <= 136, "scene uses {bytes} bytes");
}

#[test]
#[cfg(target_pointer_width = "64")]
fn inline_controls_fit_the_existing_span_budget() {
    use crate::styled::inline::Span;
    // Both the pending word and the current line store spans by value.
    // Preserve the pre-control size on the two 64-bit fixture hosts.
    let bytes = size_of::<Span>();
    assert!(bytes <= 88, "inline span uses {bytes} bytes");
}
