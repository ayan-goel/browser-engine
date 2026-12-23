//! Replay a fixture's exact line measurements without timing traversal or placement.
use engine::layout::Font;
use engine::paint::Painter;
use std::cell::RefCell;
use std::hint::black_box;

#[derive(Default)]
pub struct Trace(RefCell<Vec<(String, Font, f64)>>);

impl Trace {
    pub fn measure(&self, painter: &Painter, text: &str, font: Font) -> f64 {
        let width = painter.measure(text, font);
        self.0.borrow_mut().push((text.to_owned(), font, width));
        width
    }

    pub fn check(&self, painter: &Painter) {
        let measure = painter.line_measure();
        for (text, font, expected) in self.0.borrow().iter() {
            assert_eq!(measure(text, *font).to_bits(), expected.to_bits());
        }
    }

    pub fn batch(&self, painter: &Painter) {
        // Amortize clock reads over identical layout sequences. Renew the
        // callback each time so a run cannot inherit the last line's key.
        let entries = self.0.borrow();
        for _ in 0..32 {
            let measure = painter.line_measure();
            for (text, font, _) in entries.iter() {
                black_box(measure(text, *font));
            }
        }
    }
}
