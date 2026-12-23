# Shell, records and privacy

**M2 address entry (B06–B09, N03–N05).** Keep edits inert. Use the
[offline entry rules](../decisions/072-entry-policy.md) only for submitted
address text. An HTTPS candidate or a search decision grants no navigation
authority. The native reader accepts only the fixture result. Treat all
other submissions as denials under the provisional reader rules below.
Keep queries and providers out of profiles and history.

**M2 offline actions (B12, N01–N02, S01–S03).** In a separate Rust model,
register up to 16 live bundled documents. The trusted shell supplies window
mode, exact committed address, foreground selection and direct user intent.
Deny unsolicited requests, pop-ups and unknown capabilities. Show the
committed origin, mode and capability in one pending prompt. Require explicit
one-use approval for a simulated handoff to a fixed mock viewer. Cancel
pending work on deselection, stop, navigation or closure. No IPC, persistence,
native launch or change in reader authority. The [standalone Mac checks](../decisions/055-fixture-actions.md)
supply synthetic gestures and decisions to this [model](../decisions/033-offline-actions.md).
The [test shell](../decisions/075-actions-shell.md) also exercises
the controls in the selected reader window using scoped synthetic clicks.
Keep both builds separate from the ordinary reader and signed host.

**Synthetic transfers (B11–B12, P01–P04, S01–S03).** In the offline model,
require a separate one-use approval and explicit chooser or destination
decision. Expose only the selected compiled sample, once. Accept only
synthetic download chunks into one memory stage of up to 64 KiB. Require a
1–60 character ASCII stem starting with a letter or digit and continuing
with letters, digits, hyphens or underscores, followed by `.txt`. Compare
names and extensions without ASCII case distinctions. Refuse collisions.
Report byte progress. Discard partial data on cancellation, size mismatch
or revocation. Only exact completion publishes a quarantined entry. Reveal
metadata on user request without opening. Keep at most eight completed
entries per mode, clear transfers independently and discard private entries
on final private close. No host paths, OS quarantine claims or real transfers.

**Page session (A01–A03, B06–B09, N01–N05).** The offline
[session interface](../../crates/session/session.h) gives a shell one event
call and a list of effects. Apply effects in order and take them all before
the next event. Issue renderer calls from every tab on a launcher connection
in the order taken. On cancel, stop both services for that document and
release its frames. Report every service outcome, including a lost service,
or the load waits forever. Enforce call deadlines in the shell, since the
session has no clock. Never retry on the session's behalf.
[ADR 095](../decisions/095-page-session.md) gives the rules for the
[controlled caller](../decisions/096-signed-pages.md).

For [broker receipts](../decisions/111-broker-freshness.md), supply
readable buffers through the call even for retired work. Queued effects
take priority. Otherwise accept a stale receipt with no effects and
without reading the URL or body. Only a matching open or fetch can
consume either buffer. An invalid current reply still resolves the call.
[Both services](../decisions/153-audit-pipeline.md) preserve the last
copy on Busy and release it on every accepted event, including stale
replies. A broker success requires canonical fragment-free URL bytes,
media and length matching the pending role, and zero HTTP status. Failures
carry no URL, body or media. Reserve DNS for opens and HTTP codes for
terminal statuses. Reject inconsistent receipts before advancing a scan.

For [v4 sessions](../decisions/101-session-v4.md), rebuild both sides with
the appended SessionReceipt.style_blocks byte (offset 56, record size 64
on the 64-bit ABI). Copy the document's mask on successful HTML open.
Bit 0 blocks style elements and bit 1 blocks style attributes. Missing
policy is a lost service. Supply zero for every failure and subresource.
Forward the complete [v4 packet](isolation.md#page-packets-v4) with the
effect's mode and identities. Use width, height and offset on each scan
or raster effect for page_reply_limit. These fields describe the request
even after a resize. The commit carries the title in SessionTitle
and the whole content height. Place each frame at its reported offset.
Hit coordinates are relative to that frame.

**M2 provisional reader (B2, B5, N01–N02).** Keep at most one pending
fixture destination per tab, separate from the committed snapshot.
Display its path and origin beneath the address field without exposing
a query or fragment. Keep drafts and committed titles unchanged. Admit a
single preparation per hop and up to five fixture redirects. Check the tab,
generation and hop before dispatch, redirect, failure, cancellation and
commit. Replacement, denied address entry, stop and tab teardown retire
queued work. Only a matching prepared result installs the final address,
document, scene and history together at the current viewport. Preserve
document identity on fragment moves and replace it on reload. Ignore input
from a retired document. A redirected traversal consumes its target once
without adding a copy of the current address. An idle renderer failure
requires manual recovery. [ADR 046](../decisions/046-reader-navigation.md)
defines the reader's in-process boundary. The native shell shares two active
preparation slots and up to 16 waiting jobs across windows, with only the
latest queued job per tab. Fail excess work visibly without replacing the
commit. Keep active jobs independent of the session lifetime. Stop, denial,
replacement and close revoke delivery without blocking input. No automatic
retry or new source of document bytes.

On [direct traversal](../decisions/217-reader-restore.md), a replacement
job may consume one previous bundled layout. Keep the same dispatch,
failure and retirement rules. A successful local move or reload evicts
the slot. A replacement can save only the outgoing document that moved
into history. Keep Library removal keyed to the existing history stacks.

**M2 offline profile.** The isolated [profile policy](../decisions/024-offline-profile.md)
admits only committed, exact index, guide and color document keys from the
ordinary shell. Reject private access and all decorated addresses. History
recording and session saving start off independently. Keep one recent visit
and one confirmed bookmark per key. Only a deliberate rename supplies a
label (1–64 UTF-8 bytes of letters, numbers, spaces, hyphens or apostrophes).
Search locally with at most 128 UTF-8 bytes. Save at most 16 ordered tab keys
for lazy selection. Never open them automatically. Clearing preferences
disables capture and drops the session. Reject stale writes even after a clear of empty history.
The ordinary shell uses a [native Library](../decisions/044-native-library.md)
sheet. Keep the application profile out of self-tests and private windows.
[Bookmark shortcuts](../decisions/223-bookmark-actions.md) edit the
name of an existing bookmark and open a single current match in a
new tab. Disable the row after a different search, review or dismissal.
Record eligible address changes after successful navigation when enabled.
Never use a draft, failed navigation, tab switch or reflow as a visit.
Opting into Saved Tabs allows an explicit save of the current window.
Review the ordered list in Library and open one selected address in a new tab.
Never replace the saved list on launch or exit. For [individual removal](../decisions/076-history-removal.md)
confirm one full visit key at its observed revision while idle. Remove it
and every matching saved tab atomically. While the edit is pending, ignore
matching visits and keep matching tabs out of Reopen even on a new close.
On success or uncertain sync, retire matching closed readers across this
Library. Check current, Back and Forward entries. Leave open readers alone.

Clearing history removes visits, saved tabs and all recently closed tabs
for that Library without changing bookmarks or preferences. Revoke the
last closed tab immediately on acceptance, even for a queued clear.
Ignore closes until it finishes.

**Fixture transactions.** In an existing private app directory use a dedicated
owner-only subdirectory and one versioned file of at most 256 bytes. Serialize
access. Read and validate the current revision before an edit. Sync the new
file, rename on the same volume, then sync the directory. Discard interrupted
staging data only after verifying the committed state. Report a failure to
confirm durability separately. Never repair or replace an unsupported file.

**Offline profile bridge.** Trusted native calls on a background worker
supply a version, window mode, private app directory, action, bounded UTF-8
arguments and observed revision for edits. Return owned results and typed
errors without record contents on failure. No renderer or page access.

**Failed reads.** [ADR 078](../decisions/078-manual-retry.md) allows
one explicit repeat of a failed eligible fixture navigation. Preserve
the old address, page and both history stacks until the new read commits.
No automatic dispatch, rejected input disclosure or exception to TLS policy.

## Composed services

The [controlled service client](../decisions/096-signed-pages.md) uses
one off-main session and two independently authenticated XPC connections.
Take all effects before applying another event. The broker returns one
canonical document URL, typed content and a mandatory style policy.
Transfer its bytes without interpreting HTML in the client. Only the
session can issue a resource fetch. Check cleanup before the first frame
and retain no broker child for later scrolling.

The session frame, title and destination commit together. A stopped
navigation must reject an already completed reply without emitting a
scan. A prior page keeps its history on navigation failure. Never allow
data from an unconfirmed renderer or lost broker to replace it.
The test client has no ordinary browser or profile entry point.
