# 078 · A failed fixture read retains one retry

**M2 · 2026-12-22 · B08–B09, N01–N02, P04**

A repeat of a failed Back must traverse the existing entry. Submitting
its URL again would create an append and clear the forward stack. Keep
the original history movement in the owning Rust reader until consumed
or superseded. Only a direct request for an exact, undecorated fixture
can retain this plan after queue refusal, transport error or HTTP status.
Never save a rejected draft. Never retry automatically. A certificate,
policy or redirect refusal cannot offer an override.

The native frame carries a separate, copied fixture key and a nonzero
retry number when eligible. A resize preserves the number. Consume it
once and dispatch with a fresh generation. Stale requests do not cancel
other work or change history. Moving to another document, cancelling
or performing another input action retires the offer.

This is a private frame ABI change to version 3. Rebuild the Rust archive
and all callers together. It does not change the renderer wire versions,
grant network authority or authorize resubmission. A future public path
will need its own policy for safe destination display and allowed methods.
[Reader ABI v4](219-reader-projection.md) later extends the copied
fragment array and retains this retry contract.
[ADR 095](095-page-session.md#failure) defines it for the page session.
