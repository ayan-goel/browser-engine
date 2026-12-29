# 317 · Deliberate site search

**2026-12-29 · M4, B06–B09, F01–F02, P01 · Offline policy**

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

The first implementation checks policy and constructs URLs in memory.
It adds no event, permission on the wire or sending path.
