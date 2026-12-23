use super::{Font, Painter, text};
use crate::font::Prefix;
use std::cell::RefCell;

impl Painter {
    pub fn measure(&self, text: &str, font: Font) -> f64 {
        if font.size == 0. {
            return 0.;
        }
        // Layout's callback cannot return a typed error. An unmeasurable
        // candidate forces a wrap. If retained, its geometry fails replay.
        self.faces[text::index(font)]
            .measure(text, font.size)
            .unwrap_or(f64::INFINITY)
    }

    /// Use for one layout pass. Dropping the callback releases its copy of
    /// up to 4 KiB of document text even after an unsuccessful reflow.
    pub fn line_measure(&self) -> impl Fn(&str, Font) -> f64 + '_ {
        // Even a text-free page pays for eager 4 KiB copies in the interpreter.
        // Initialize the inline buffer only on the first nonzero measurement.
        let prefix = RefCell::new(None);
        move |text, font| {
            if font.size == 0. {
                return 0.;
            }
            prefix
                .borrow_mut()
                .get_or_insert_with(|| Prefix::new(&self.faces))
                .measure(text::index(font), text, font.size)
                .unwrap_or(f64::INFINITY)
        }
    }
}
