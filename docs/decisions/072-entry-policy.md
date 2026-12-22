# 072 · Offline address classification

**Adopted for M2 fixtures · 2026-12-22 · B06–B09, N03–N05, P01–P04**

The [reader](../../crates/browser/src/reader/event.rs) accepts submitted
addresses on the existing `open:` path. Editing belongs to the shell.
The [Rust classifier](../../crates/browser/src/entry.rs) can also model an
edit without inspecting any text. Keep link activation and redirects on
[reference resolution](016-resource-boundary.md) so a page cannot invoke
address entry rules.

## Fixture or host

Share the reader's raw byte limit, control check and outer space trimming.
Reserve the exact three bundled filenames even with a suffix, references
beginning with `/`, `./`, `../`, `?` or `#`, and absolute fixture addresses.
Resolve relative references against the committed page. Keep the query
during exact document lookup, so even `guide.html?` fails. Ignore fragments
only for lookup. The [fixture table](../../crates/browser/src/site.rs)
supplies both the reserved names and the permitted document bytes.

Joining all input as fixture references first lets `example.org/../guide.html`
erase a host and select a bundled page. Trying host syntax first for all
input misclassifies `guide.html` as a DNS name. Instead, require an explicit
relative prefix for directory paths and use `Url::parse_address` for other
addresses. This costs a leading `./` for paths like `section/../guide.html`.
Require `Get::document` for HTTPS candidates and providers to include the
shared blocked-port check. Return only a destination, with no DNS, pinning
or transport. The [broker gate](036-broker-authority.md) remains closed.

## Search intent

Use a positive grammar independent of parse errors. After trimming, require
at least two runs of Unicode alphanumeric characters separated by ASCII
spaces and at least one alphabetic character overall. This excludes valid
single-word, numeric-only and punctuated searches. It also prevents a failed
URL, including a credential, scheme or port, from becoming a query.

Only a trusted ordinary submission can supply a one-call provider opt-in.
Require an absolute HTTPS endpoint without a query or fragment. Report the
validated endpoint alone. Never include the words in that result, construct
a search URL or retain a preference. Private submissions cannot use that
opt-in. The reader supplies no provider in either mode. Adding preferences
to the [profile](024-offline-profile.md) would require storage and private
lifetime rules that this offline exercise does not need.
