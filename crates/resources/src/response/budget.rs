use super::HttpError;

const DECODED_LIMIT: usize = 16 * 1024 * 1024;
const DOCUMENT_LIMIT: usize = 64 * 1024 * 1024;

/// Cumulative HTTP output for a single document, including discarded hops.
#[derive(Default)]
pub struct DocumentBudget {
    used: usize,
}

impl DocumentBudget {
    pub fn used(&self) -> usize {
        self.used
    }

    pub(super) fn charge(&mut self, decoded: usize, count: usize) -> Result<(), HttpError> {
        // INVARIANT: Count payload before allocation. Charge the valid prefix
        // even when a span crosses a limit so splitting reads cannot change
        // the remaining allowance. A discarded response cannot refund bytes.
        let resource_left = DECODED_LIMIT - decoded;
        let document_left = DOCUMENT_LIMIT - self.used;
        let admitted = count.min(resource_left).min(document_left);
        self.used += admitted;
        if admitted == count {
            Ok(())
        } else if document_left <= resource_left {
            Err(HttpError::DocumentLimit)
        } else {
            Err(HttpError::DecodedLimit)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decoded_limit_applies_before_copy_even_for_expanding_output() {
        // Identity coding cannot exceed the smaller wire ceiling. Exercise
        // the accounting boundary directly without enabling another coding.
        let mut budget = DocumentBudget::default();
        budget.charge(0, DECODED_LIMIT - 1).unwrap();
        budget.charge(DECODED_LIMIT - 1, 1).unwrap();
        assert_eq!(
            budget.charge(DECODED_LIMIT, 1),
            Err(HttpError::DecodedLimit)
        );
        assert_eq!(budget.used(), DECODED_LIMIT);
        let mut whole = DocumentBudget::default();
        assert_eq!(
            whole.charge(0, DECODED_LIMIT + 1),
            Err(HttpError::DecodedLimit)
        );
        assert_eq!(whole.used(), budget.used());
    }

    #[test]
    fn oversize_span_cannot_leave_a_reusable_prefix() {
        let mut budget = DocumentBudget {
            used: DOCUMENT_LIMIT - 1,
        };
        assert_eq!(budget.charge(0, 2), Err(HttpError::DocumentLimit));
        assert_eq!(budget.used(), DOCUMENT_LIMIT);
    }
}
