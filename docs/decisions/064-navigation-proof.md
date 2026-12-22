# 064 · Native navigation proof

**Test only · 2026-12-22 · M2 · B2, B06–B09, N01–N02**

Extend [native fixture replacement](051-native-navigation.md) in a separate
self-test executable. Keep both the Rust feature and Swift compilation
condition off in the app. A [fixed reply](../../crates/browser/src/bridge/navigation/probe.rs)
can select a redirect to the bundled color page, a denied external destination,
a certificate failure, HTTP 404 or a transport failure. Neither the address
field nor document content can choose one. The certificate case represents
a trusted diagnosis in the reader. It exercises no TLS code.

Bind a reply to one job at dispatch. After real preparation, borrow the job
on the main actor and check its ticket. Ignore unknown codes, stale tickets
and jobs without a prepared result. In particular, queue refusal must still
use ordinary failure handling. A redirect returns a provisional snapshot and
a new job for the same bounded queue. A failure returns only a snapshot.
Attempt ordinary delivery of the old result in either case to exercise the
stale check. Keep each frame and job under the usual independent ownership.

A scripted sequence of frames would miss the reader's history and generation
checks. Counting presentations would include layout and miss same-address
reloads. Expose the reader's existing dispatch and commit counters in this
build instead. Preparing the original hop costs an extra parse and makes
the race deterministic. These counts describe document dispatches and
history commits, never packets, TLS handshakes or parser invocations.
