# 317 · Deliberate site search

**2026-12-29 · M4, B06–B09, F01–F02, P01 · Site search sheet**

The owner approved user-initiated searches and simple forms on public
HTTPS sites. Start with a single text or search input using GET. Keep
passwords, payment, login, saved credentials and automatic submission out.
Address entry has no implicit search provider.

A page may delegate search to another HTTPS origin. Resolve its proposed
action against the committed document. Show the actual destination in
trusted UI before input and require an explicit submission. Never give
the page or a script the draft. Limit the UTF-8 text to 512 bytes and
encode it as one URL-encoded pair under a reviewed search key. Replace
any old query. Do not copy page values, fragments or extra controls.
An allowlist leaves less common field names inert but avoids turning
arbitrary forms into data collection prompts.

Reject a document with a sandbox, legacy CSP, non-ASCII policy or
form-action restriction for now. Evaluating only the initial target
could miss a redirected restriction. A default-src directive alone
does not control form submission. Keep the public broker's peer checks
on every hop. Never offer to retry or replay a submission through
reload or history.

## Isolated form discovery

The renderer associates at most one plain submitter with one search or
text input inside a GET form. Other controls, explicit external ownership,
disabled inputs, named submitters and button overrides suppress the offer.
Page hits use the existing 256-byte limit. An ASCII unit separator followed
by `get:`, the field key, a colon and the action distinguishes a proposal
from a URL. A separate node map keeps it out of CSS. Authored hyperlinks
cannot supply the prefix. No input value is part of this record.

For public HTML with a form marker and no policy restriction, broker tags
32–35 carry the usual two low style bits with a positive site search grant.
The receipt exports the grant as bit 6. Old tags 21–24, controlled replies,
errors and resources carry no grant. The session strips the grant before
discovery and holds it until the matching page commits. This costs a bounded
HTML marker scan but keeps the usual response wire unchanged on other pages.
The shell still has to check every proposal on a visible click.

## Session

The trusted caller first asks for the recipient of a point on a specific
document and frame. A pending navigation, missing permission, stale or
out-of-view hit yields no recipient. Resolve the same point again on
explicit submission. Keep the resulting URL only for active navigation.
A failed submission has no retry, and committing it records that it
cannot be reloaded or returned to, even across a same-document move.

## D01 · Editing on the Mac

Compared a row under the address with an attached sheet, using the
[Galley design study](../design/directions/README.md), the existing
Find row and the [Mac sheet pattern](https://developer.apple.com/design/human-interface-guidelines/sheets).
The row displaced the page and shortened the available origin label.
The sheet keeps the clicked frame still, allows the recipient to wrap,
and temporarily blocks other controls in that window. Use Galley's
signal color for the recipient, a heavy line on focus and a filled
Search button. Opening or dismissing the sheet never submits a request.
The caller checks that the tab, session and window still agree on submit.
