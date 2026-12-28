# Shell, navigation and records

## Address entry

Pass the committed URL, text and trusted event to
[`entry::classify`](../../crates/browser/src/entry.rs). `Editing` returns
immediately. `Submit` uses no provider. Only the offline Rust harness uses
`SubmitWithProvider`. It supplies the window mode and endpoint for one
decision. [ADR 072](../decisions/072-entry-policy.md) defines the query
subset and fixture precedence. The reader maps a fixture to a provisional
history append and rejects every other result with an existing local error.
Links and redirects continue to use `Page::destination`.

## Provisional reader

The [reader input path](../../crates/browser/src/reader/event.rs) accepts
immediate events and starts deferred fixture replacements. Rust tests
also drive these operations synchronously.

1. Capture `reader.document()` when receiving input. Pass it with the action,
   coordinates and measurement callback to `begin`. Non-navigation events
   finish locally. On navigation, keep the ticket. `pending()` returns the
   ticket and provisional label. Use `snapshot()` for the committed page.
2. Call [`dispatch(ticket, None)`](../../crates/browser/src/reader/navigation.rs)
   once. For a synthetic redirect, pass `Some(location)` and the active
   ticket instead. The new job's `ticket()` supersedes the old hop.
3. Move the job to a bounded worker and call `prepare` with local metrics.
   Discard an empty result. Return a completion to the owner for
   `commit(result, measure)`. If the viewport changed, delivery uses
   [the latest CSS width](../decisions/202-reader-width.md) for both
   conditional styles and layout. Only success produces a new history commit.
4. Use `cancel(ticket)` for delayed stop and `fail(ticket, error)` for a
   loading failure. On idle renderer loss, pass the affected root to
   `begin` with `renderer-failed`. Drop the reader on close. See
   [ADR 046](../decisions/046-reader-navigation.md) for lifetime and costs.

For [Back and Forward](../decisions/217-reader-restore.md), dispatch
moves a single previous layout into the job. The worker still parses
the destination. A hit avoids repeating layout at equal width.
Failed and cancelled jobs never return the slot to the reader.

The [native header](../../crates/platform-macos/Reader.h) v2 keeps the
pending destination separate from the committed URL. After input, Swift
copies the current frame and takes any newly dispatched replacement.
The [queue](../../crates/platform-macos/ReaderQueue.swift) runs preparation
off-main. The [delivery check](../../crates/browser/src/bridge/navigation.rs)
rejects obsolete work before touching the frame. An unstarted job delivered
at queue capacity reports a loading failure. The view stops pending work on
Esc and the window does so before retaining or dropping a closed tab.
[ADR 051](../decisions/051-native-navigation.md) records ownership and limits.

[ADR 064](../decisions/064-navigation-proof.md) adds a separate
[Mac test build](../../tests/macos/host.mk). Only that build attaches a
fixed reply to a job before queue submission. The main actor passes the
returned job to Rust before trying normal delivery. Successful redirects
use the same provisional snapshot copy, presentation and queue as input.
Read the [test counters](../../crates/browser/src/bridge/navigation/probe.rs)
between events, including after a stale result has returned.

## M2 offline records

The [profile](../../crates/browser/src/profile.rs) derives a new normal snapshot
from one [validated](../../crates/browser/src/profile/input.rs) command and an
expected revision. The fixture allowlist shares constants with the document
resolver. [ADR 024](../decisions/024-offline-profile.md) explains what the shell
must supply. The [store](../../crates/browser/src/profile/storage.rs) locks the
private directory and validates the current [encoding](../../crates/browser/src/profile/codec.rs)
before each change. The ordinary [Library sheet](../../crates/platform-macos/LibrarySheet.swift)
presents [controls](../../crates/platform-macos/LibraryView.swift) and
[confirmation actions](../../crates/platform-macos/LibraryActions.swift).
The [coordinator](../../crates/platform-macos/LibraryStore.swift) serializes
edits, coalesces visits and waits for writes before quitting.
After an [uncertain write](../verification/shell.md#uncertain-library-writes)
it discards the snapshot and waiting intents. New edits require an explicit reload.
[ADR 044](../decisions/044-native-library.md) explains manual snapshots,
private exclusion and the application directory.

The [native client](../../crates/platform-macos/ProfileClient.swift) copies
the Rust-owned reply before release. Use it off the main thread and keep
the observed revision with each edit. Only trusted shell code and synthetic tests call it.

For [one confirmed visit](../decisions/076-history-removal.md), the sheet
binds the control to its review and sends `RemoveVisit` through the same
client. The coordinator blocks matching reopens until the outcome is
known. On the main thread the [profile bridge](../../crates/browser/src/profile/native.rs)
checks the retained generation and [navigation stacks](../../crates/browser/src/history.rs)
without copying history into Swift or reading disk.

## M2 offline actions

[Actions](../../crates/browser/src/actions.rs) binds prompts and one-time replies to
[registered fixture documents](../../crates/browser/src/actions/documents.rs).
The shell harness selects the foreground document and supplies the gesture.
[ADR 033](../decisions/033-offline-actions.md) defines the trust assumptions.
The [chooser](../../crates/browser/src/actions/chooser.rs) returns one selected
compiled sample. [Downloads](../../crates/browser/src/actions/downloads.rs)
move from a revocable stage into a mode-specific in-memory collection.
The [standalone adapter](../../tests/macos/actions/bridge.rs) lends a
single owner to the [AppKit workflows](../../tests/macos/actions/Workflow.swift)
for a synchronous test run. [ADR 055](../decisions/055-fixture-actions.md)
keeps synthetic inputs out of the app and signed host. The separate
[reader test](../decisions/075-actions-shell.md) installs that same panel
in trusted chrome. [The host](../../tests/macos/actions/shell/ActionHost.swift)
observes selection after control dispatch, chains the selected page's
presentation callback and uses the reader's close notification.

## Signed host boundary

`make verify` builds the [test host](../../tests/macos/host.mk) separately with
`HOST_PROBE` and a private test identity. Only this variant exercises the
external sentinels, loopback denials and [three launches](../verification/shell.md#signed-native-host)
for private isolation, saved tabs and recovery. Normal launch keeps
automatic persistence disabled by default.

During the first launch the [driver](../../tests/macos/recovery.py) starts
a separate signed fixture process for each attached queue request. The
[attachment](../../tests/macos/FixtureLifetime.swift) waits off-main and
binds loading loss to the Rust ticket or idle loss to the page and exact
delivery. Only the test build includes these controls. See
[ADR 057](../decisions/057-host-recovery.md) for process ownership.

The Wasmi [host probe](../../crates/isolator/src/host_probe.rs) is a feature-gated,
bounded v2 entry point for the signed test XPC service. It accepts one fixed
viewport and a caller-provided output buffer. The service exits after one
request. [RenderClient](../../tests/macos/RenderClient.swift) owns the connection,
validates the entire frame, process identity and access results, and waits
for exit. The [cases](../../tests/macos/ChildChecks.swift) choose recovery.
The test host, service and control share one [probe](../../tests/macos/AccessChecks.swift).
The browser target embeds neither the test client nor the service.

In the distinct signed page build, [TabReload](../../tests/page-study/TabReload.swift)
holds the actual color reload ticket while [TabLauncher](../../tests/page-study/TabLauncher.swift)
obtains a signed raster or observes premature exit. Only the matched
delivery can replace the displayed bitmap. An idle interruption belongs
to that successful job, independent of scroll. [ADR 074](../decisions/074-tab-recovery.md)
describes the boundary between trusted scene preparation and signed paint.

The reader frame ABI v3 adds `failed_address` and `retry`. Only a nonzero
retry number enables a single `retry:<number>` job. Dispatch and deliver it
with the same ownership rules as an ordinary navigation. The failed key
never replaces the committed URL.

[Reader ABI v4](../decisions/219-reader-projection.md) adds per-item
vertical displacement and horizontal stretch to the copied fragment
list. The client must check the version before reading any entries.
Use the current display indices to project an accessible link across
scroll updates. Keep text offsets in UTF-16 and discard them on
document replacement. This change is independent of raster packet v4.

## Page session

[`Tab::handle`](../../crates/session/src/tab.rs) maps one
[event](../../crates/session/src/event.rs) to a list of
[effects](../../crates/session/src/effect.rs).

- [travel](../../crates/session/src/tab/travel.rs) handles addresses, links,
  history movement, stop and retry.
- [replies](../../crates/session/src/tab/replies.rs) handles service results
  and commits.
- [load](../../crates/session/src/load.rs) owns one provisional document and
  [gather](../../crates/session/src/gather.rs) its scans and fetches, using
  [PageAssembly](../../crates/protocol/src/assembly.rs) with the opening
  receipt's style mask and the launcher's own scan identities.
- [surface](../../crates/session/src/surface.rs) chooses bands and keeps the
  links of published frames. It checks current coverage, document title
  and extent at the current size. Pixels belong to the caller.
- [wire](../../crates/session/src/wire.rs) encodes and validates renderer
  [v4 packets](../contracts/isolation.md#page-packets-v4) against the
  awaited scan phase or full raster window. A document refusal is terminal.
- [ffi](../../crates/session/src/ffi/mod.rs) implements the
  [C header](../../crates/session/session.h). It holds the library's unsafe
  code. [Broker admission](../decisions/111-broker-freshness.md) checks
  the queue and the load's outstanding call before accessing either buffer.
  The load checks the same ticket again when handling the event.

The crate builds as a Rust library. The signed composition must link it into
the single static archive with the reader, since two archives would carry
two Rust runtimes and two document counters.

## Two-service page driver

[PageSession](../../crates/platform-macos/Pages/Session.swift) owns one
Rust handle. Copy the bounded text, title and bytes immediately after
each effect. [PageDriver](../../crates/platform-macos/Pages/Driver.swift)
calls BrokerClient for opens and fetches. Match the receipt's IDs, then
return its URL, body and style mask to Rust. Use PageClient on its serial
owner for every scan and frame. The callback reports observations for
the offscreen test. A real UI still needs asynchronous scheduling and
a foreground generation check before presentation.

The [service signing study](../decisions/161-service-seal.md) uses this
driver unchanged for one offscreen color page. Its private package adds
launch rules at signing time. Both services retain their ordinary workers
and peer checks.

The [access build](../decisions/129-composition-access.md) compiles an
extra same-file extension with a private copy of this driver. It submits
a mismatched scan and an out-of-order fetch on the two existing clients.
Only that build includes the startup guards and checked tools.

## Open File

Only the [separate package](../../crates/platform-macos/LocalFile/build.sh)
compiles these files. [Open File](../../crates/platform-macos/LocalFile/OpenFile.swift)
holds the one chooser and accepts only the app's own menu item as a sender.
[PickedFile](../../crates/platform-macos/LocalFile/PickedFile.swift) reads
once through its descriptor and forgets the path.

The [service](../../crates/platform-macos/LocalFile/Service/main.swift)
owns the worker. It waits without reaping, then reaps under the same lock
that Stop uses, so a kill can only reach a child it still owns. Host and
service pin each other's signed code as in [ADR 050](../decisions/050-launch-identity.md).
The [pipe](../../crates/platform-macos/LocalFile/WorkerPipe.swift) sizes
every read from the host's own request. The [run](../../crates/platform-macos/LocalFile/LocalRun.swift)
sends one operation at a time, merges view changes and schedules page
timers. It knows no path. See [ADR 235](../decisions/235-local-file.md).

## Trial app

Only the [separate target](../../crates/platform-macos/LivePath/build.sh)
defines `LIVE_PATH`. Without it the shared host files compile as before.

| Part | Job |
| --- | --- |
| [LiveTab](../../crates/platform-macos/LivePath/LiveTab.swift) | One tab's session, on the main thread. Joins its state with the bundled reader's frame |
| [LiveHub](../../crates/platform-macos/LivePath/LiveHub.swift) | The one broker client and renderer client, call order, leases and [document-specific release results](../decisions/305-confirmed-release.md) |
| [LivePage](../../crates/platform-macos/LivePath/LivePage.swift) | Checked frames of the committed page, scroll and clicks |
| [LiveFailure](../../crates/platform-macos/LivePath/LiveFailure.swift) | The browser's words for each reason |
| [Bridge](../../crates/platform-macos/LivePath/bridge.rs) | One Rust archive and the address decision |
| [Broker recipe](../../crates/platform-macos/LivePath/broker.sh) | The broker service with one of three children |
| [Lock](../../crates/platform-macos/LivePath/ready.py), [recipe](../../crates/platform-macos/LivePath/activate.sh), [start](../../crates/platform-macos/LivePath/open.sh) | The trial day, refused today |

`ReaderPage` offers each action to the live tab first and passes each bundled
frame through it. See [ADR 244](../decisions/244-live-path-app.md).
