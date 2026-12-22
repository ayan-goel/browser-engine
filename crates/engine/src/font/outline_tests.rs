use super::*;
use outline::{Budget, Outlines};

#[test]
fn verifies_control_bounds_for_empty_simple_and_compound_glyphs() {
    let font = Font::bundled().unwrap();
    for (id, expected) in [
        (36, (20., 0., 1464., 1352.)),
        (50, (84., -20., 1395., 1356.)),
        (72, (80., -20., 838., 965.)),
        (171, (80., -20., 838., 1424.)),
    ] {
        let b = font.outline(id).unwrap().bounds().unwrap();
        assert_eq!((b.x_min, b.y_min, b.x_max, b.y_max), expected);
    }
    assert!(font.outline(3).unwrap().bounds().is_none());
    assert!(font.outline(u16::MAX).is_err());
}

#[test]
fn decodes_every_pinned_outline_within_one_glyph_budget() {
    let font = Font::bundled().unwrap();
    for id in 0..font.count {
        font.outline(id)
            .unwrap_or_else(|e| panic!("glyph {id}: {e:?}"));
    }
}

fn short(data: &[u8]) -> Vec<u8> {
    let mut offsets = vec![0, 0];
    offsets.extend(((data.len() / 2) as u16).to_be_bytes());
    offsets
}

#[test]
fn rejects_cycles_out_of_range_locations_and_oversized_flag_repeats() {
    let cycle = [255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0];
    let outlines = Outlines::new(&cycle, &[0, 0, 0, 8], 0, 1).unwrap();
    assert!(matches!(
        outlines.read(0, &mut Budget::default()),
        Err(FontError::Malformed)
    ));
    assert!(Outlines::new(&cycle, &[0, 0, 0, 9], 0, 1).is_err());
    assert!(Outlines::new(&cycle, &[0, 8, 0, 7], 0, 1).is_err());
    let repeats = [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0x39, 3];
    let offsets = short(&repeats);
    let outlines = Outlines::new(&repeats, &offsets, 0, 1).unwrap();
    assert!(matches!(
        outlines.read(0, &mut Budget::default()),
        Err(FontError::Malformed)
    ));
}

// Three on-curve points at (0,0), (8,0), (8,8). The header understates
// the bounds deliberately so placement must consult the decoded coordinates.
const TRIANGLE: [u8; 20] = [
    0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0x31, 0x33, 0x35, 8, 8, 0,
];

#[test]
fn scales_translates_and_attaches_components_by_point() {
    let mut data = TRIANGLE.to_vec();
    data.extend([
        255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 42, 0, 0, 254, 3, 32, 0, 0, 0, 0, 0, 2, 0,
    ]);
    let outlines = Outlines::new(&data, &[0, 0, 0, 10, 0, 22], 0, 2).unwrap();
    let shape = outlines.read(1, &mut Budget::default()).unwrap();
    let b = shape.bounds().unwrap();
    assert_eq!((b.x_min, b.y_min, b.x_max, b.y_max), (-2., 3., 10., 15.));
}

#[test]
fn limits_depth_and_total_work_across_siblings_and_calls() {
    let mut data = TRIANGLE.to_vec();
    let mut offsets = short(&data);
    for child in 0..12 {
        data.extend([255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, child, 0, 0]);
        offsets.extend(((data.len() / 2) as u16).to_be_bytes());
    }
    let outlines = Outlines::new(&data, &offsets, 0, 13).unwrap();
    let mut budget = Budget::default();
    for id in [10, 11] {
        outlines.read(id, &mut budget).unwrap();
    }
    assert!(matches!(
        outlines.read(12, &mut budget),
        Err(FontError::Limit)
    ));
    for (visits, points) in [(1, 3), (2, 2)] {
        let mut budget = Budget { visits, points };
        if points == 3 {
            outlines.read(0, &mut budget).unwrap();
        }
        assert!(matches!(
            outlines.read(0, &mut budget),
            Err(FontError::Limit)
        ));
    }
}

#[test]
fn retains_quadratic_controls_and_contour_order() {
    let font = Font::bundled().unwrap();
    let o = font.outline(50).unwrap();
    assert_eq!(
        o.contours().map(<[Point]>::len).collect::<Vec<_>>(),
        [12, 11]
    );
    assert!(o.contours().flatten().any(|p| !p.on_curve));
    assert!(
        font.outline(36)
            .unwrap()
            .contours()
            .flatten()
            .all(|p| p.on_curve)
    );
}

#[test]
fn rotates_a_component_with_a_scaled_word_offset() {
    let mut data = TRIANGLE.to_vec();
    data.extend([
        255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 8, 131, 0, 0, 0, 3, 255, 254, 0, 0, 64, 0, 192, 0, 0, 0,
    ]);
    let outlines = Outlines::new(&data, &[0, 0, 0, 10, 0, 23], 0, 2).unwrap();
    let shape = outlines.read(1, &mut Budget::default()).unwrap();
    let b = shape.bounds().unwrap();
    assert_eq!((b.x_min, b.y_min, b.x_max, b.y_max), (-6., 3., 2., 11.));
}

#[test]
fn rejects_truncated_coordinates_and_instructions() {
    for n in 1..19 {
        let offsets = [0, 0, 0, 0, 0, 0, 0, n];
        let outlines = Outlines::new(&TRIANGLE, &offsets, 1, 1).unwrap();
        assert!(matches!(
            outlines.read(0, &mut Budget::default()),
            Err(FontError::Malformed)
        ));
    }
    let mut data = TRIANGLE;
    data[13] = 12;
    let outlines = Outlines::new(&data, &[0, 0, 0, 10], 0, 1).unwrap();
    assert!(matches!(
        outlines.read(0, &mut Budget::default()),
        Err(FontError::Malformed)
    ));
}
