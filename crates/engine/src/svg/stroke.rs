//! A stroke as outlines to fill. Every piece winds the same way, so pieces
//! that overlap add up to one solid line.
use super::{Contours, Point};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Cap {
    Butt,
    Round,
    Square,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Join {
    Miter,
    Round,
    Bevel,
}

#[derive(Clone, Copy)]
pub(super) struct Line {
    pub width: f64,
    pub cap: Cap,
    pub join: Join,
    pub miter: f64,
}

fn area(points: &[Point]) -> f64 {
    let next = points.iter().cycle().skip(1);
    points
        .iter()
        .zip(next)
        .map(|(a, b)| a.0 * b.1 - b.0 * a.1)
        .sum()
}

fn push(out: &mut Contours, mut points: Vec<Point>) {
    if area(&points) < 0. {
        points.reverse();
    }
    out.push(points);
}

fn circle(out: &mut Contours, center: Point, radius: f64) {
    let steps = 16;
    let point = |i: i32| {
        let (sin, cos) = (f64::from(i) / f64::from(steps) * std::f64::consts::TAU).sin_cos();
        (center.0 + radius * cos, center.1 + radius * sin)
    };
    push(out, (0..steps).map(point).collect());
}

/// Cut lines into dashes. An odd list repeats once to become even.
pub(super) fn dashed(
    contours: Contours,
    closed: &mut Vec<bool>,
    pattern: &[f64],
    offset: f64,
) -> Contours {
    let total: f64 = pattern.iter().sum();
    if pattern.is_empty() || total <= 0. || pattern.iter().any(|n| *n < 0.) {
        return contours;
    }
    let mut out = Contours::new();
    for (mut points, closed) in contours.into_iter().zip(closed.iter()) {
        if *closed && let Some(first) = points.first() {
            points.push(*first);
        }
        // Give up on patterns finer than anyone could see.
        let length: f64 = points
            .windows(2)
            .map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1))
            .sum();
        if length / total > 2_000. {
            out.push(points);
            continue;
        }
        let cycle = if pattern.len() % 2 == 1 { 2 } else { 1 };
        let mut at = offset.rem_euclid(total * f64::from(cycle));
        let mut index = 0;
        while at >= pattern[index % pattern.len()] {
            at -= pattern[index % pattern.len()];
            index += 1;
        }
        let mut left = pattern[index % pattern.len()] - at;
        let mut dash: Vec<Point> = Vec::new();
        for pair in points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let size = (b.0 - a.0).hypot(b.1 - a.1);
            let mut done = 0.;
            while size - done > left {
                done += left;
                let t = done / size;
                let cut = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                if index % 2 == 0 {
                    if dash.is_empty() {
                        dash.push(a);
                    }
                    dash.push(cut);
                    out.push(std::mem::take(&mut dash));
                } else {
                    dash = vec![cut];
                }
                index += 1;
                left = pattern[index % pattern.len()].max(1e-6);
            }
            left -= size - done;
            if index % 2 == 0 {
                if dash.is_empty() {
                    dash.push(a);
                }
                dash.push(b);
            }
        }
        if dash.len() > 1 {
            out.push(dash);
        }
    }
    *closed = vec![false; out.len()];
    out
}

pub(super) fn outline(contours: &Contours, closed: &[bool], line: Line) -> Contours {
    let half = line.width / 2.;
    let mut out = Contours::new();
    for (points, &closed) in contours.iter().zip(closed) {
        let mut points = points.clone();
        points.dedup_by(|a, b| (a.0 - b.0).hypot(a.1 - b.1) < 1e-9);
        if closed && points.len() > 2 {
            let (first, last) = (points[0], points[points.len() - 1]);
            if (first.0 - last.0).hypot(first.1 - last.1) < 1e-9 {
                points.pop();
            }
        }
        if points.len() < 2 {
            // A point alone shows only the caps around it.
            match (line.cap, points.first()) {
                (Cap::Round, Some(&p)) => circle(&mut out, p, half),
                (Cap::Square, Some(&(x, y))) => push(
                    &mut out,
                    vec![
                        (x - half, y - half),
                        (x + half, y - half),
                        (x + half, y + half),
                        (x - half, y + half),
                    ],
                ),
                _ => {}
            }
            continue;
        }
        let count = points.len();
        let sides = if closed { count } else { count - 1 };
        let unit = |i: usize| {
            let (a, b) = (points[i % count], points[(i + 1) % count]);
            let size = (b.0 - a.0).hypot(b.1 - a.1);
            ((b.0 - a.0) / size, (b.1 - a.1) / size)
        };
        for i in 0..sides {
            let (mut a, mut b) = (points[i], points[(i + 1) % count]);
            let (dx, dy) = unit(i);
            if line.cap == Cap::Square && !closed {
                if i == 0 {
                    a = (a.0 - dx * half, a.1 - dy * half);
                }
                if i + 1 == sides {
                    b = (b.0 + dx * half, b.1 + dy * half);
                }
            }
            let (nx, ny) = (-dy * half, dx * half);
            push(
                &mut out,
                vec![
                    (a.0 + nx, a.1 + ny),
                    (b.0 + nx, b.1 + ny),
                    (b.0 - nx, b.1 - ny),
                    (a.0 - nx, a.1 - ny),
                ],
            );
        }
        let joints = if closed { 0..count } else { 1..count - 1 };
        for i in joints {
            join(
                &mut out,
                points[i],
                unit((i + count - 1) % count),
                unit(i),
                line,
            );
        }
        if line.cap == Cap::Round && !closed {
            circle(&mut out, points[0], half);
            circle(&mut out, points[count - 1], half);
        }
    }
    out
}

fn join(out: &mut Contours, p: Point, before: Point, after: Point, line: Line) {
    let half = line.width / 2.;
    let cross = before.0 * after.1 - before.1 * after.0;
    let dot = before.0 * after.0 + before.1 * after.1;
    // Nearly straight, as inside every flattened curve. The gap is too thin
    // to see, and a joint for each would multiply the work.
    if dot > 0.995 {
        return;
    }
    if line.join == Join::Round {
        return circle(out, p, half);
    }
    // The gap opens on the outside of the turn.
    let side = if cross > 0. { -1. } else { 1. };
    let corner = |d: Point| (p.0 - d.1 * half * side, p.1 + d.0 * half * side);
    let (a, b) = (corner(before), corner(after));
    let mut points = vec![p, a];
    // One over the sine of half the angle between the lines.
    let reach = (2. / (1. + dot)).sqrt();
    if line.join == Join::Miter && dot > -0.9999 && reach <= line.miter {
        let middle = (a.0 + b.0 - 2. * p.0, a.1 + b.1 - 2. * p.1);
        let size = middle.0.hypot(middle.1);
        let far = half * reach;
        points.push((p.0 + middle.0 / size * far, p.1 + middle.1 / size * far));
    }
    points.push(b);
    push(out, points);
}
