use super::{
    areas::{self, Area},
    demand::*,
    size::Sizer,
    *,
};
use crate::css::{Breadth, Line, MAX_TRACKS};
use crate::styled::table::Slots;

fn px(n: f64) -> Breadth {
    Breadth::Size(Length::Px(n))
}

fn demand(range: std::ops::Range<usize>, minimum: f64, preferred: f64) -> Demand {
    Demand {
        range,
        floor: Floor::Content(0.),
        minimum,
        preferred,
    }
}

fn run(sides: &[[Breadth; 2]], demands: &[Demand], space: Space, gap: f64) -> Vec<f64> {
    let mut tracks: Vec<_> = sides.iter().map(|s| Track::new(*s, None)).collect();
    let mut sizer = Sizer {
        tracks: &mut tracks,
        gap,
        stretch: false,
    };
    sizer.run(demands, space);
    tracks.iter().map(|t| t.base).collect()
}

#[test]
fn intrinsic_passes_differ_only_where_content_allows() {
    use Breadth::*;
    let both = |sides: &[[Breadth; 2]], demands: &[Demand]| {
        [Space::Minimum, Space::Content(Bounds::default())]
            .map(|space| run(sides, demands, space, 0.))
    };
    let item = [demand(0..1, 30., 60.)];
    for (side, expected) in [
        ([Auto, Auto], [30., 60.]),
        ([MinContent, MinContent], [30., 30.]),
        ([MaxContent, MaxContent], [60., 60.]),
        ([Auto, Flex(1.)], [30., 60.]),
        ([px(0.), Flex(1.)], [0., 60.]),
        ([px(0.), Flex(0.5)], [0., 30.]),
        ([Auto, px(40.)], [30., 40.]),
        ([Auto, px(10.)], [10., 10.]),
        ([MinContent, px(10.)], [30., 30.]),
        ([px(5.), Auto], [5., 60.]),
        ([px(5.), MinContent], [5., 30.]),
        ([px(5.), px(8.)], [5., 8.]),
    ] {
        let [minimum, preferred] = both(&[side], &item);
        assert_eq!([minimum[0], preferred[0]], expected, "{side:?}");
    }
    // One fraction serves every track, so the largest need decides it.
    let sides = [[px(0.), Flex(1.)], [px(0.), Flex(3.)]];
    let demands = [demand(0..1, 5., 20.), demand(1..2, 5., 30.)];
    assert_eq!(both(&sides, &demands), [[0., 0.], [20., 60.]]);
}

#[test]
fn spanning_items_grow_the_tracks_their_step_names() {
    use Breadth::*;
    let definite = Space::Definite(100.);
    // Extra space goes to the auto track, not to its fixed neighbour.
    let sides = [[px(20.), px(20.)], [Auto, Auto], [px(10.), px(10.)]];
    assert_eq!(
        run(&sides, &[demand(0..3, 50., 50.)], definite, 5.),
        [20., 10., 10.]
    );
    // Under pressure a fixed minimum yields first up to its own maximum.
    let sides = [[px(10.), px(25.)], [MinContent, px(5.)]];
    assert_eq!(
        run(&sides, &[demand(0..2, 50., 50.)], Space::Minimum, 0.),
        [25., 25.]
    );
    // Flexible tracks share a spanning minimum by factor.
    let sides = [[MinContent, Flex(1.)], [MinContent, Flex(3.)]];
    assert_eq!(
        run(&sides, &[demand(0..2, 80., 80.)], Space::Minimum, 0.),
        [20., 60.]
    );
    let sides = [[MinContent, Flex(0.)]; 2];
    assert_eq!(
        run(&sides, &[demand(0..2, 80., 80.)], Space::Minimum, 0.),
        [40., 40.]
    );
    // Narrow spans settle first, so wide ones only extend the open track.
    let sides = [[Auto, Auto]; 3];
    let demands = [
        demand(0..3, 60., 60.),
        demand(0..2, 40., 40.),
        demand(0..1, 30., 30.),
    ];
    assert_eq!(run(&sides, &demands, Space::Minimum, 0.), [30., 10., 20.]);
}

fn place(lines: &[[[Line; 2]; 2]], explicit: [usize; 2], budget: usize) -> areas::Placement {
    let mut slots = Slots::default();
    assert!(slots.take(65_536 - budget));
    areas::place(lines.iter().copied(), explicit, Fill::Row, &mut slots)
}

#[test]
fn lines_outside_the_bounded_grid_keep_one_track() {
    use Line::*;
    let far = |start, end| place(&[[[start, end], [Auto; 2]]], [2, 0], 65_536);
    let area = |p: &areas::Placement| p.areas[0][0].clone();
    let end = far(Number(i32::MAX), Auto);
    assert_eq!(
        (area(&end), end.counts[0]),
        (MAX_TRACKS - 1..MAX_TRACKS, MAX_TRACKS)
    );
    let start = far(Number(i32::MIN), Auto);
    assert_eq!((area(&start), start.before[0]), (0..1, MAX_TRACKS));
    let all = far(Number(i32::MIN), Number(i32::MAX));
    assert_eq!(area(&all), 0..2 * MAX_TRACKS);
    let span = far(Number(MAX_TRACKS as i32 - 1), Span(1000));
    assert_eq!(area(&span), MAX_TRACKS - 2..MAX_TRACKS);
}

#[test]
fn spans_and_skipped_tracks_charge_the_budget_before_storage() {
    use Line::*;
    let block = [[Span(3), Auto], [Span(4), Auto]];
    let plain = [[Auto; 2]; 2];
    let shape =
        |areas: &[Area]| -> Vec<_> { areas.iter().map(|[c, r]| (c.len(), r.len())).collect() };
    // Three by four cells cost eleven beyond the first.
    let fits = place(&[block, plain], [3, 0], 11);
    assert_eq!(shape(&fits.areas), [(3, 4), (1, 1)]);
    let refused = place(&[block, block, plain], [3, 0], 10);
    assert_eq!(shape(&refused.areas), [(1, 1); 3]);
    // A line far from the tracks costs every track it skips.
    let distant = [[Number(8), Auto], [Auto; 2]];
    assert_eq!(place(&[distant], [3, 0], 5).counts[0], 8);
    assert_eq!(place(&[distant], [3, 0], 4).counts[0], 3);
}

// A plain matrix with one step at a time, as the specification reads.
fn reference(items: &[[Option<usize>; 2]], spans: &[[usize; 2]], columns: usize) -> Vec<Area> {
    let mut taken = std::collections::HashSet::new();
    let mut areas = vec![[0..0, 0..0]; items.len()];
    let mut set = |taken: &mut std::collections::HashSet<_>, i: usize, c: usize, r: usize| {
        let [w, h] = spans[i];
        taken.extend((r..r + h).flat_map(|y| (c..c + w).map(move |x| (x, y))));
        areas[i] = [c..c + w, r..r + h];
    };
    let free = |taken: &std::collections::HashSet<_>, i: usize, c: usize, r: usize| {
        let [w, h]: [usize; 2] = spans[i];
        !(r..r + h).any(|y| (c..c + w).any(|x| taken.contains(&(x, y))))
    };
    for (i, item) in items.iter().enumerate() {
        if let [Some(c), Some(r)] = *item {
            set(&mut taken, i, c, r);
        }
    }
    let [mut c, mut r] = [0, 0];
    for (i, item) in items.iter().enumerate() {
        if item[1].is_some() {
            continue;
        }
        if let Some(column) = item[0] {
            r += usize::from(column < c);
            c = column;
            while !free(&taken, i, c, r) {
                r += 1;
            }
        } else {
            while c + spans[i][0] > columns || !free(&taken, i, c, r) {
                c += 1;
                if c + spans[i][0] > columns {
                    (c, r) = (0, r + 1);
                }
            }
        }
        set(&mut taken, i, c, r);
    }
    areas
}

#[test]
fn skipping_searches_match_a_cell_by_cell_reference() {
    let mut seed = 11_u32;
    let mut next = |n: u32| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        ((seed >> 16) % n) as usize
    };
    for columns in [1, 3, 5, 64, 70, 130].into_iter().cycle().take(600) {
        let count = 1 + next(24);
        let (mut items, mut spans, mut lines) = (vec![], vec![], vec![]);
        for _ in 0..count {
            let span = [1 + next(columns.min(66) as u32), 1 + next(3)];
            let c = next(3) == 0;
            let c = c.then(|| next((columns - span[0] + 1) as u32));
            let r = (c.is_some() && next(2) == 0).then(|| next(6));
            let edge = |at: Option<usize>, n: usize| {
                [
                    at.map_or(Line::Auto, |at| Line::Number(at as i32 + 1)),
                    Line::Span(n as u16),
                ]
            };
            lines.push([edge(c, span[0]), edge(r, span[1])]);
            items.push([c, r]);
            spans.push(span);
        }
        let placed = place(&lines, [columns, 0], 65_536);
        assert_eq!(
            placed.areas,
            reference(&items, &spans, columns),
            "{lines:?}"
        );
    }
}
