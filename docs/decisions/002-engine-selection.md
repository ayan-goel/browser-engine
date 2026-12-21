# 002 · Explicit engine selection

**Proposed · 2026-12-21 · [N03–N05](../../SPEC.md#engine-selection)**

## Context

A page can appear incomplete because of missing CSS, a failed resource or a
script error. None of these signals establishes that repeating a navigation is
safe. Even a GET may carry a sensitive token or trigger an action.

## Decision

Default live pages to WebKit. Keep each tab on one engine and make that engine
visible. Offer a fresh, user-confirmed read in a second tab only when policy
permits it. Evaluate origin preferences on eligible new navigations. Keep the
two histories, session data and permissions independent.

For example, a documentation page with unsupported layout can offer a WebKit
visit. A submitted checkout, a sign-in callback or a request with unknown method
cannot be converted into a fresh read of the same address.

## Alternatives

Automatic fallback would hide failures and could duplicate requests. Swapping
the engine in place would require a false equivalence between two history and
document models. Sharing cookies would expand the effect of a custom-engine flaw.

## Consequences and review

A user may need to sign in again in the other engine. The previous tab stays
available for comparison. Revisit only with evidence about confusing transitions
and a reviewed design that preserves request intent and credential isolation.
