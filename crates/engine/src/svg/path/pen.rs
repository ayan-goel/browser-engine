//! Outlines in the units of the drawing, flattened as they are drawn.
use super::*;

/// Outlines under construction, already in the drawing's units.
pub(in crate::svg) struct Pen {
    pub done: Contours,
    current: Vec<Point>,
    /// Whether each finished contour returned to its start on purpose.
    pub closed: Vec<bool>,
    map: Matrix,
    tolerance: f64,
    at: Point,
    start: Point,
    left: usize,
}

impl Pen {
    pub fn new(map: Matrix, tolerance: f64, points: usize) -> Self {
        Self {
            done: Vec::new(),
            current: Vec::new(),
            closed: Vec::new(),
            map,
            tolerance,
            at: (0., 0.),
            start: (0., 0.),
            left: points,
        }
    }

    fn push(&mut self, point: Point) {
        if self.left > 0 {
            self.left -= 1;
            self.current.push(self.map.apply(point));
        }
    }

    pub fn move_to(&mut self, point: Point) {
        self.finish(false);
        self.start = point;
        self.at = point;
    }

    fn begin(&mut self) {
        if self.current.is_empty() {
            self.push(self.at);
        }
    }

    pub fn line_to(&mut self, point: Point) {
        self.begin();
        self.push(point);
        self.at = point;
    }

    pub fn curve_to(&mut self, a: Point, b: Point, end: Point) {
        self.begin();
        let start = self.at;
        // Half the longest leg of the control polygon bounds the distance
        // from the chord, which falls with the square of the step count.
        let bend = |p: Point, q: Point, r: Point| {
            let [p, q, r] = [p, q, r].map(|v| self.map.apply(v));
            (p.0 - 2. * q.0 + r.0).hypot(p.1 - 2. * q.1 + r.1)
        };
        let most = bend(start, a, b).max(bend(a, b, end));
        let steps = (0.75 * most / self.tolerance).sqrt().ceil().clamp(1., 64.) as usize;
        for i in 1..=steps {
            let t = i as f64 / steps as f64;
            let u = 1. - t;
            let w = [u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t];
            self.push((
                w[0] * start.0 + w[1] * a.0 + w[2] * b.0 + w[3] * end.0,
                w[0] * start.1 + w[1] * a.1 + w[2] * b.1 + w[3] * end.1,
            ));
        }
        self.at = end;
    }

    fn quadratic(&mut self, c: Point, end: Point) {
        let mix = |p: Point| (p.0 + (c.0 - p.0) * 2. / 3., p.1 + (c.1 - p.1) * 2. / 3.);
        self.curve_to(mix(self.at), mix(end), end);
    }

    /// SVG 2 appendix B.2.4, then one cubic for each quarter turn.
    pub fn arc(&mut self, (rx, ry): Point, turn: f64, (large, sweep): (bool, bool), end: Point) {
        let (mut rx, mut ry) = (rx.abs(), ry.abs());
        let start = self.at;
        if rx < 1e-9 || ry < 1e-9 || start == end {
            return self.line_to(end);
        }
        let (sin, cos) = turn.to_radians().sin_cos();
        let half = ((start.0 - end.0) / 2., (start.1 - end.1) / 2.);
        let (x, y) = (cos * half.0 + sin * half.1, cos * half.1 - sin * half.0);
        let over = (x / rx).powi(2) + (y / ry).powi(2);
        if over > 1. {
            rx *= over.sqrt();
            ry *= over.sqrt();
        }
        let below = (rx * y).powi(2) + (ry * x).powi(2);
        let above = ((rx * ry).powi(2) - below).max(0.);
        let sign = if large == sweep { -1. } else { 1. };
        let k = sign * (above / below).sqrt();
        let (cx, cy) = (k * rx * y / ry, -k * ry * x / rx);
        let center = (
            cos * cx - sin * cy + (start.0 + end.0) / 2.,
            sin * cx + cos * cy + (start.1 + end.1) / 2.,
        );
        let first = ((y - cy) / ry).atan2((x - cx) / rx);
        let last = ((-y - cy) / ry).atan2((-x - cx) / rx);
        let mut sweep_by = last - first;
        if sweep && sweep_by < 0. {
            sweep_by += std::f64::consts::TAU;
        } else if !sweep && sweep_by > 0. {
            sweep_by -= std::f64::consts::TAU;
        }
        let parts = (sweep_by.abs() / std::f64::consts::FRAC_PI_2)
            .ceil()
            .max(1.);
        let step = sweep_by / parts;
        let handle = 4. / 3. * (step / 4.).tan();
        let map = |x: f64, y: f64| {
            let (x, y) = (x * rx, y * ry);
            (cos * x - sin * y + center.0, sin * x + cos * y + center.1)
        };
        for i in 0..parts as usize {
            let a = first + step * i as f64;
            let b = a + step;
            let ((sa, ca), (sb, cb)) = (a.sin_cos(), b.sin_cos());
            self.curve_to(
                map(ca - handle * sa, sa + handle * ca),
                map(cb + handle * sb, sb - handle * cb),
                map(cb, sb),
            );
        }
        self.at = end;
    }

    pub fn close(&mut self) {
        self.finish(true);
        self.at = self.start;
    }

    pub fn finish(&mut self, closed: bool) {
        if !self.current.is_empty() {
            self.done.push(std::mem::take(&mut self.current));
            self.closed.push(closed);
        }
    }

    /// Everything before the first error still draws, as SVG requires.
    pub fn data(&mut self, text: &str) {
        let mut reader = Reader(text.as_bytes());
        let mut command = 0;
        let mut control = None;
        while self
            .command(&mut reader, &mut command, &mut control)
            .is_some()
        {}
        self.finish(false);
    }

    fn command(
        &mut self,
        reader: &mut Reader<'_>,
        command: &mut u8,
        control: &mut Option<(u8, Point)>,
    ) -> Option<()> {
        reader.space();
        let next = *reader.0.first()?;
        if next.is_ascii_alphabetic() {
            *command = next;
            reader.0 = &reader.0[1..];
        } else if matches!(*command, 0 | b'z' | b'Z') {
            return None;
        }
        let relative = command.is_ascii_lowercase();
        let at = self.at;
        let near = |(x, y): Point| {
            if relative {
                (x + at.0, y + at.1)
            } else {
                (x, y)
            }
        };
        let kind = command.to_ascii_uppercase();
        // The handle that a smooth curve mirrors, only from its own kind.
        let mirrored = |wanted: u8| match *control {
            Some((kind, c)) if kind == wanted => (2. * at.0 - c.0, 2. * at.1 - c.1),
            _ => at,
        };
        let mut handle = None;
        match kind {
            b'M' => {
                let point = near(reader.pair()?);
                self.move_to(point);
                // Further pairs are lines.
                *command = if relative { b'l' } else { b'L' };
            }
            b'L' => {
                let point = near(reader.pair()?);
                self.line_to(point);
            }
            b'H' => {
                let x = reader.number()?;
                self.line_to((if relative { at.0 + x } else { x }, at.1));
            }
            b'V' => {
                let y = reader.number()?;
                self.line_to((at.0, if relative { at.1 + y } else { y }));
            }
            b'C' | b'S' => {
                let a = if kind == b'S' {
                    mirrored(b'C')
                } else {
                    near(reader.pair()?)
                };
                let (b, end) = (near(reader.pair()?), near(reader.pair()?));
                self.curve_to(a, b, end);
                handle = Some((b'C', b));
            }
            b'Q' | b'T' => {
                let c = if kind == b'T' {
                    mirrored(b'Q')
                } else {
                    near(reader.pair()?)
                };
                let end = near(reader.pair()?);
                self.quadratic(c, end);
                handle = Some((b'Q', c));
            }
            b'A' => {
                let radii = reader.pair()?;
                let turn = reader.number()?;
                let flags = (reader.flag()?, reader.flag()?);
                let end = near(reader.pair()?);
                self.arc(radii, turn, flags, end);
            }
            b'Z' => self.close(),
            _ => return None,
        }
        *control = handle;
        Some(())
    }
}
