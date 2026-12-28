# Native shell and profile

See the [focused M2 runs](../m2-readiness.md#focused-m2-runs) for shared setup and coverage limits.

## Reader chrome study

For the [M7 comparison](../decisions/191-reader-chrome.md), use an
offscreen Apple Silicon session with the local Rust 1.88.0 toolchain
and cached locked inputs. Run `sh tests/chrome-study/run.sh` from the
root. It builds a separate ad hoc development executable with the
ordinary reader bridge. The window must remain unordered throughout.
Do not start the application or open a profile. The study's generated
files live under `target/chrome-study/`.

| Capture prefix | Window in points | Check |
| --- | --- | --- |
| reading | 1,044 × 781 | Three titles, Library, committed location, and an 820 × 725 article |
| crowded | 940 × 730 | Selected title, local key, tab count and overflow affordance for 16 tabs |
| retry | 440 × 744 | Private status, failed guide URL, Retry and the retained color article |
| minimum | 440 × 300 | Compact tab count, no Library and an unclipped committed address |

Review each prefix with both `-light.png` and `-dark.png`. Compare
[wide](../design/reading-light.png) and [compact](../design/retry-dark.png)
captures to their study references. Check the host, active tab and
privacy text at original scale. Require no clipping or overlap in
the control area. Allow the document to continue past the viewport.
The harness checks containment and point geometry,
sends two native button actions at 1,044 pt and checks a long committed
fragment at 440 pt. The image hashes identify observations and do not
replace that review. This stage does not establish keyboard operation,
accessibility tree order, input editing, a live retry or private storage
behavior. Use the regular shell checks for current shipping behavior.

[Field Notes](../decisions/196-field-notes.md) adds four start captures.
Compare `start-light` and `start-private` at 1,044 × 781 pt, then
`start-compact` at 440 × 744 and `start-minimum` at 440 × 300.
Check the ordered chapter titles in both appearances. At minimum
height all three buttons must fit without the landscape or footer.
The [chapter checks](../../tests/chrome-study/StartChecks.swift)
exercise New tab, close, rail collapse, a retained close button and
a retained chapter row. Verify all three delivered titles and addresses.
Closing during a pending read must leave the previous reader intact.

[The tab comparison](../decisions/200-study-tabs.md) reuses the wide
window with one independent reader per chapter. Compare `tabs-light`
and `tabs-private` with the wide reading reference. Require the first
row to be selected, the two remaining titles to fit, the committed
color address to match the article, and the Library to appear only
in the ordinary run. The [interaction checks](../../tests/chrome-study/TabChecks.swift)
restore zoom and scroll, change a background title, close one of two
readers with equal URLs and exercise a fragment. Retire a preview on
tab selection and close during a pending navigation before delivery.
The last reader stays on the guide in both runs.

The [text projection checks](../../crates/platform-macos/TextProjectionChecks.swift)
also put two overlapping linked words in reverse paint order. Require
Find and accessible text to follow the source, the topmost word to
receive the pointer, and both accessible entries to retain the indices
of their original fragments.

## Native shell

The [recovery driver](../../tests/macos/verify-host.py) requires both the
signed host and every helper to finish as expected. When comparing frame
generations, settle pending layout while older callbacks remain held.
Check the exact generation again after their release.

[Shell checks](../../crates/platform-macos/ShellChecks.swift) exercise independent
windows and tabs, private disposal, last-tab close, overflow, reopen, draft suspension,
Esc, Return and denied navigation with intact forward history offline.
Manually test ⌘+/−/0 and moving the window between displays. Check that the
File and Document menus affect only the key window. Close an ordinary tab,
switch to a private window and verify ⇧⌘T stays unavailable there.

[Chrome checks](../../crates/platform-macos/ChromeChecks.swift) cover the tab
column, its narrow form, crowded tabs and the native window buttons at
1,052 × 781 and 440 × 300 pt. They write reviewable pictures of the whole window frame to
`target/chrome/`. Compare each with [ADR 246](../decisions/246-galley.md#captures)
in light and dark.

[Miniature checks](../../crates/platform-macos/MiniatureChecks.swift) compare
each picture with the page's own layout and require no second paint on scroll,
replacement on commit and width change, bands for a long page, the three
crowded forms, the memory budget, release on close and none in a private
window. [Ruler checks](../../crates/platform-macos/RulerChecks.swift) start
hidden and compare the numbers with the layout. [Match checks](../../crates/platform-macos/MatchChecks.swift)
require Return to submit the typed text and never a match.
[Position checks](../../crates/platform-macos/PlaceChecks.swift) cover consent,
one write on leaving, removal, clearing and a private window beside them.

[Shortcut checks](../../crates/platform-macos/ShortcutChecks.swift) supply an
offscreen key window for native menu dispatch. [Text checks](../../crates/platform-macos/TextChecks.swift)
exercise find, link drag versus click, a separate test pasteboard, accessibility
labels and stale action rejection. Verify VoiceOver reading order, wrapped link
activation and normal copy and paste with synthetic text on the desktop.
In a disposable account only, use `open target/Browser.app`. With ⌘N,
⇧⌘N and ⌘T, check that a background commit leaves focus and the selected
title intact. In the home page, find `navigation` and cycle past both ends
with ⌘G and ⇧⌘G. Copy fixture text, paste into ⌘L and cancel with Esc.
Check link focus and Return after zoom and a backing-scale change. Record
the two observed scale factors. Keep any unavailable desktop step open.

Inspect `target/loading.png` during the native run. The existing address
must remain in the field with the pending destination on its own line.
Check the pending label after a redirect while preserving the active draft
and after stop, denial and replacement.

## Reader text projection

Use [ADR 219](../decisions/219-reader-projection.md). Check the Rust
bridge on both hosts. On Apple Silicon rebuild Swift with its Rust
archive. Use the offscreen self-test, with no profile and only the
test pasteboard.

```sh
cargo test --offline --locked -p browser --lib -- reader:: bridge::
cargo test --offline --locked --release -p browser --lib -- reader:: bridge::
make native-test
make release
target/release/Reader --self-test
```

Require [the bridge check](../../crates/browser/src/bridge/metadata/projection.rs)
to distinguish fixed, sticky, ordinary and stretched runs at three
scroll positions. Require [text projection checks](../../crates/platform-macos/TextProjectionChecks.swift)
to cover fractional scroll at 2× zoom, an indivisible flag grapheme,
a non-text action, a fully clipped action and a retained element.
Check word selection, Find ordinal preservation through zoom, reverse
navigation, dismissal, replacement and stale accessibility actions in
[the interaction checks](../../crates/platform-macos/TextChecks.swift).
Keep live VoiceOver and physical desktop evidence separate.

In both builds also require `Restored reader actions passed.` after
returning from the guide. The editor must close on Back. Check that
reused geometry has a fresh link, the old frame and prefix are empty
and the first link cannot reactivate. After Forward require a new
generation with the same guide text and a successful reverse search.
Repeat through `make navigation-test` with the synthetic delivery probe.

## Focus and accessibility

`make native-test` runs the [focus cases](../../crates/platform-macos/FocusChecks.swift)
with a simulated key window. Require `Focus checks passed.` and
`Accessibility order passed.`

1. Close a tab in an ordinary window, then press ⇧⌘T in a private one.
   Neither window may gain a tab, and the ordinary entry must survive.
2. Commit a page in the other window during an address edit. The key window,
   editor, draft, title and next typed character must stay where they were.
3. Press ⌘G through every match and once more to reach the first. Then
   ⇧⌘G must return to the last.
4. Zoom to 130 percent, press Tab and compare pixels. The first change must
   be at the zoomed link. Return must open it.

The [accessibility cases](../../crates/platform-macos/AccessibilityChecks.swift)
read the tree that VoiceOver receives. VoiceOver stays off. Require tabs,
toolbar, address and page in order, the page text in reading order and one
element with full text and height for each wrapped link. Follow
[children exposed by AppKit](../../crates/platform-macos/ReaderAccessibility.swift).
A label on a control's view alone does not reach its exposed cell.

## Denials in the shipped app

Run `make app-access-test`. It builds Browser.app as shipped and loads the
[shared probe](../../tests/macos/AccessChecks.swift) into it from a
[separate library](../../tests/macos/access/Injected.swift). The
[driver](../../tests/macos/access/verify.py) compares the code hash before
and after and rejects an app that contains the probe. The self-test uses
temporary records and never opens the app's own profile.

Require six refusals at launch and six more after windows, tabs, Library
and recovery have run. The same library, files and port must allow all
six in an unsandboxed control. The listener and files must stay untouched.
The driver starts the app's executable directly, not through Finder.

## Visible desktop run

`make desktop-rehearse` runs the visible cases offscreen and is part of
`make verify`. On a Mac left alone for ten minutes with its screen unlocked:

```sh
make desktop-test
```

It takes real key status for the focus cases, presents Library as a sheet
with a temporary profile and shows the B3 and B4 fixture windows. The
program exits 3 without showing anything if the screen is locked, asleep or recently used,
and 4 if someone returns. The [clipboard step](../../tests/macos/desktop/Clipboard.swift)
runs only in visible desktop mode after the idle check. Preserve one
plain-text item or an empty board in process. Skip mixed, multiple or
unsupported items and representations over 1 MiB. Require the actual
copy and paste result before giving desktop credit. A changed board
must never be overwritten on cleanup. The rehearsal uses only a private
board and checks original bytes, later copies and non-text refusal.

For the backing-scale move, connect a display with a different scale and run:

```sh
make display-test
```

It runs at once, takes under two minutes including the build and moves one
window to the other display and back. Require both scale factors in the
output, the same focused link, pixels equal to a page first painted on that
display and Return opening the link on each.

### Attended run with Sidecar

Prebuild with `make attended-build`. With the owner's go-ahead and
Sidecar extending the unlocked desktop, use the [attended runner](../../tests/macos/desktop/attended.sh).
Launch Services gives the test windows key status even when the invoking
terminal cannot. The visible runs use the existing temporary test profile.
Start only while the desktop is reserved for the test. Stop if the person
resumes input, the screen sleeps or the session locks.

```sh
sh tests/macos/desktop/attended.sh focus
sh tests/macos/desktop/attended.sh actions
sh tests/macos/desktop/attended.sh move
```

The focus case includes real copy and paste. A skipped clipboard check
cannot pass the runner. Record both display identities as distinct using
the screen numbers, then require the window center, key focus, zoom,
scroll, address, fresh pixel comparison and Return on both. The move
case prefers a different scale. Two equal scales give movement evidence
only. Only `Backing-scale transition passed.` counts toward the final
scale change. The strict `display-test` still refuses equal scales.

## Offline address classification

Run the focused B2 checks with the bundled pages and synthetic addresses.

```sh
cargo test --locked --offline -p browser --lib -- entry:: reader:: site:: history:: bridge::
```

The [classifier cases](../../crates/browser/src/entry/tests.rs) check inert
editing, fixture precedence, HTTPS canonicalization, IPv4 and IPv6 literals,
blocked ports, malformed input, one-call consent, private refusal and the
4,095–4,097 byte boundary. Check that the search result contains only the
provider. The [reader regression](../../crates/browser/src/reader/tests.rs)
requires zero document dispatches and commits for a host followed by
`/../guide.html`. The explicit relative control must dispatch and commit once.
Use `make navigation-test` on the Mac to check the native field as well.
Four typed hosts with parent segments must produce no job or history
entry. The explicit relative control enters the ordinary two-hop fixture
case with one final commit.
[Pending work](../../crates/browser/src/reader/provisional.rs) must retire
on denial without losing forward history. The test has no transport or
native provider controls.

Check `Cross-window history clear passed.` during native and signed
runs. A stale clear must leave both windows unchanged. An accepted
clear must remove both reopen entries immediately and suppress new
ones until completion. Also record guide visits, queue Clear during a
save, try ⇧⌘T in both windows and verify each fresh close can reopen.
Check `target/library-clear.png` at 440 pt
for the full description of what is removed and kept.

## M2 fixture records

The duplicate-descriptor case must reject another writer while the first
is live, permit acquisition immediately after owner teardown and retain
the successor's lock after the duplicate closes.

Run `cargo test --locked --offline -p browser profile::` for the isolated
[policy tests](../../crates/browser/src/profile/tests.rs). Check default-off
capture, exact keys, private rejection, local search, rename and removal,
history and preference clearing, stale tickets and ordered lazy candidates.
Add `cargo test --locked --offline -p browser --lib -- profile:: history:: bridge::`
for the [retained stack](../../crates/browser/src/history.rs) and generation
checks. Removing one visit must preserve unrelated duplicate tabs in order,
reject a missing visit even when saved and invalidate the old save ticket.
The same filter runs [storage cases](../../crates/browser/src/profile/storage_tests.rs)
in fresh temporary directories. Check busy and unsafe paths, truncated and
complete staging files, byte preservation on version or damage errors, stale
saves and reopen after clearing. The codec checks all truncations of a maximal
record and malformed payloads with matching checksums. Check B3 controls and the
[P1–P2 signed launches](#signed-native-host) separately.

For an interrupted writer, run
`cargo test --offline --locked -p browser profile::storage::restart`.
The [child tests](../../crates/browser/src/profile/storage/restart.rs) exit
after a clear and sync of a later candidate (77), or after renaming the
clear itself before directory sync (78). The parent checks captured output
for a private marker, reacquires the lock, rejects stale work and verifies
that only the committed bookmark survives among the three lists. A separate
test retains the lock but substitutes a pipe for the sync descriptor.
Expect `DurabilityUnknown`, visible cleared tabs on reload and a stale
error on a late save. These are process and error checks on a live volume.

The Rust filter also tests [ABI validation](../../crates/browser/src/profile/native/tests.rs)
and ownership after replacement. Run `make native-test` on the Mac, then
`make release && target/release/Reader --self-test`. Require the final
`Profile checks passed.` line. The [native checks](../../crates/platform-macos/ProfileChecks.swift)
create a fresh owner-only temporary directory, compare committed bytes across
denials, exercise local search, reopen the store and reject an outdated save
after clearing. They do not select a personal profile or order a window.

## Uncertain Library writes

For P2 require `Library recovery checks passed.` in both Mac self-tests
above. The [checks](../../crates/platform-macos/LibraryRecoveryChecks.swift)
use a separate temporary profile. Only in self-test mode can one
[coordinator](../../crates/platform-macos/LibraryStore.swift) substitute
`.durabilityUnknown` for the successful edit at a specified revision.
The real Rust write, rename and directory sync all succeed here. Run
the [Rust restart tests](#m2-fixture-records) separately for an actual
failed sync call after rename. Neither check simulates power loss.

1. Save duplicate tab keys with two visits waiting. Expect the ordered
   replacement and only the original visit.
2. Record a visit with Clear waiting. Expect both visits and the saved
   tabs. The queued clear must expire.
3. Clear explicitly. Expect empty history and tabs with capture settings
   and the bookmark intact.

Each failure must discard the active snapshot and block writes until
explicit reload. Require exactly one revision increment, rejection of
the old ticket, then a fresh rename that survives a separate reopen
without changing visits or tabs.

## M2 foreground decisions

Run `cargo test --locked --offline -p browser actions::tests` for B4.
Check the committed origin, mode and fixed capability. Try unapproved,
denied, unsolicited, background, unsupported, pop-up and duplicate requests.
Replay a reply across owners and after deselection, stop, replacement,
reload, failed navigation or closure. Only an approved current handoff
may succeed once. Exercise 15, 16 and 17 documents and reuse capacity.
The harness models trusted input. See the [offscreen checks](#offscreen-action-workflows)
for prompt presentation and [reader controls](#reader-action-controls)
for limited shell routing. Genuine input remains open.

## M2 synthetic transfers

Run `cargo test --locked --offline -p browser actions::` in debug and with
`--release`. For B3 and B4 verify one upload delivery, cancellation at the
chooser or destination, wrong-capability refusal, safe names and explicit
reveal after completion only. Check exact chunk contents and progress, then
interrupt a partial transfer and retry the same name. Late events must leave
the retry intact. Reject duplicates including case variants. Exercise
63/64/65 byte names, 65,535/65,536/65,537 byte bodies and 7/8/9 completed
entries. Check independent clears and private teardown with two private tabs
and one ordinary tab. No host filesystem, network or viewer is involved.
Keep actual OS quarantine, restart and product integration checks separate.

## Reader action controls

On Apple Silicon macOS, run `make actions-shell-test` directly or via
`make verify`. Expect `B4 ReaderWindow decisions passed.` and
`B3 ReaderWindow transfers passed.` The [driver](../../tests/macos/actions/shell/main.swift)
uses unordered windows and a synthetic key window. No system events,
activation or profile setup. This checks AppKit target dispatch through
`performClick`. It cannot establish physical input provenance.
The full run checks both exported fixture entry points in the standalone
control and their absence in Browser.app with `nm -gjU`.

- B4 rejects bare requests, direct selectors and displaced buttons. Require
  the committed origin even during an address edit. Exercise same-address
  tabs, close, pending navigation, replacement, reload, stop, local denial,
  private transition, loss of focus and one-time handoff.
- B3 checks chooser revocation and one sample delivery. Cancel at three
  bytes, revoke a retry on reload, finish six fresh bytes and reveal the
  in-memory result. Reject a case-only duplicate. Reuse that name in a
  private window and again after final private close.
- D01 review `target/actions-shell/*.png` at 440 and 940 points in light
  and dark. Check the tabs and address, origin, mode, question, controls,
  progress and first page heading together. The [capture checks](../../tests/macos/actions/shell/Checks.swift)
  also reject a panel that covers the page, address field or selected tab.

## Offscreen action workflows

On the development Mac run `make fixture-actions-test` or include it
with `make verify`. Require both `B4 offscreen decisions passed.` and
`B3 offscreen transfers passed.` The [driver](../../tests/macos/actions/main.swift)
uses two unordered windows, synthetic selection and AppKit button actions.
No personal profile, system chooser, file transfer or viewer is involved.

- B4 checks the fragment-free origin and correct mode, foreground and
  background selection, denied pop-ups, unknown and unsolicited requests,
  contention, denial and one confirmed mock handoff. Try old approvals after
  stop, same-address replacement, blur, window switch and close/reopen.
- B3 checks chooser dismissal, focus loss after approval, single delivery of
  each compiled sample, destination dismissal, cancellation at three of six
  bytes and retry after a late cancel. Require metadata only on explicit
  reveal after finish. Reject a case-only duplicate and hide the original
  from the private window.
- D01 checks bounds and button labels. Review `target/fixture-actions/*.png`
  at 360 and 480 points in light and dark appearances. Verify the full
  origin, mode, distinct choices and readable progress and collision states.
  These captures cover the test panel only. Visible windows, keyboard
  traversal, VoiceOver and physical input provenance remain separate checks.

## Signed native host

Install the [module target](renderer.md#interpreted-worker) first. Run `make signed-host-test` on the development Mac or include it with
`make verify`. The [test build](../../tests/macos/host.mk) compiles
[probes](../../tests/macos/HostChecks.swift) under a separate app identifier.
Require the positive controls and six explicit denials on every host launch.
The [driver](../../tests/macos/verify-host.py) reuses a random test directory
inside that container only. An interruption can leave the directory behind.
Never supply a personal profile.

In the signed test host, an assertion reports its Swift file and line.
The driver must check both streams for the private marker first. Its
startup controls accept only a complete source location with an existing
file and in-range line. Paths, unknown names, extra text and an unrecognized
error must yield only the exit status. The marker takes priority even with
a valid location on the other stream. Keep every exit and receipt check.

For P1–P2 expect three fresh processes with exit codes 76, 77 and 0.

1. Start with capture off. Opt in, confirm a labeled bookmark and open
   `fixture://reader/guide.html` in [both windows](../../tests/macos/ProfileWindows.swift).
   Check the private fragment, an undecorated private tab, final closure,
   empty private reopen and refusal of a private rename. Compare exact
   ordinary bytes before and after private activity. Save index, guide, index.
2. Verify both opt-ins, visits, bookmark and ordered duplicates before
   selecting only the middle entry through Library. Queue Clear while a
   replacement is pending. Require two revisions and refusal of a stale
   save. Leave a synced copy of the pre-clear file as `pending` and exit.
3. Check [the files](../../tests/macos/RelaunchRecords.swift) before the
   first read. Require the stage to disappear, unchanged cleared bytes,
   no visits or saved tabs, retained preferences and bookmark, and an
   empty new private window. Require distinct version and damage errors
   on reads and edits of separate invalid profiles. Both files in each
   must remain byte-identical.

Require the ordinary label and exclude the exact private marker in the
ordinary snapshot and staged bytes. Exclude that marker in captured host
stdout and stderr on every launch. These checks cover test storage and
captured streams only. Use the Rust child test above for actual interruption
between file sync and rename. No simulated power loss or migration.

## Signed fixture loss and recovery

For B5 run `make signed-host-test` as above. Require the fixture exits,
cancellation, manual recovery and unclean restart result. The
[driver](../../tests/macos/recovery.py) requires four signed
[helpers](../../tests/macos/recovery/fixture.c) in order, each exiting
79 within five seconds. Its private exit acknowledgement follows process
reaping. The [host checks](../../tests/macos/RecoveryChecks.swift) run
after the manual profile save and before the first host's abrupt exit.
For both background failures require a visible notice immediately on
return. In the compact fixture with rulers off, its 44 pt row spans
the page width and its lower edge meets the page's upper edge. Check
the actual rectangles in window coordinates as well as the message.
If a recovery assertion fails, use the reported source line to
identify the field. Never print either snapshot or the raw message.

1. Hold Back to index while a second tab commits guide. Exit before
   delivery. Require the error only on the affected tab, intact guide
   text and geometry, links, scroll, focus, history and no new submission.
2. Reload explicitly. After a real guide paint in the helper, lose it
   while another tab is selected. Check sibling navigation and focus,
   the Reload diagnostic and the same preservation checks.
3. Recover manually, then hold a prepared Back while another reload wins.
   Release the old success and exit the old idle helper. Neither may
   change the winning generation, even at the same URL.
4. Stop during a held Back. Reload before releasing the helper and
   reject the late failure. Traverse color, guide and index with no
   extra entry. On launch two require a single home tab, no pending or
   dispatched replacement, no history and native restoration disabled
   before explicitly selecting the saved guide.

[ADR 057](../decisions/057-host-recovery.md) describes why this tests
process lifetime separately from frame delivery. These are offscreen
checks with a test controller and synthetic profile. Pair them with
[signed tab recovery](#signed-tab-recovery) for shell-owned isolated pixels.

## M2 provisional navigation

Run `cargo test --offline --locked -p browser reader::` with the bundled
fixtures. The [late completion test](../../crates/browser/src/reader/provisional.rs)
pauses guide layout on a worker until color commits. Expect two fixture
requests, two parses and one commit. Run the [redirect cases](../../crates/browser/src/reader/provisional/redirects.rs)
at four, five and six hops and 4,095–4,097 input bytes. Compare the pending
label and committed URL separately. Check denial, stop, tab drop, stale
input, generation exhaustion, history traversal, reload and resize during
preparation. Verify that [synthetic failures](../../crates/browser/src/reader/provisional/failures.rs)
and an over-limit HTML token leave the visible document intact. These tests
cover Rust independently of the native checks.

Run `cargo test --locked --offline -p browser -- bridge:: reader::` to
include foreign, stale, duplicate and missing results at the C boundary.
On the Mac run `make native-test` and the optimized self-test. Require
`Native navigation checks passed.` alongside the existing results.
[Native cases](../../crates/platform-macos/NavigationChecks.swift) hold a
prepared guide until color commits, then release it and require unchanged
frame generation and a single Back step. Compare the provisional label with
the committed field. Check Esc, denial, retained close and reopen, sibling
input and a background commit during editing. [Pressure cases](../../crates/platform-macos/NavigationFailureChecks.swift)
hold two deliveries, queue 16 more, replace a waiting job, refuse a further
tab and compare scene, scroll, focus and both history destinations. Close the
waiting window, release the jobs and recover explicitly after synthetic idle
loss. Check the error banner after layout because its resize is a valid frame
change. These tests do not terminate a renderer process.

## Reader traversal

Run in a fresh local target with cached Rust 1.88.0 inputs.

```sh
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
sha256sum -c tests/fixtures/SHA256SUMS
for flag in '' --release; do
    nice -n 12 cargo test --locked --offline -p browser --lib $flag -- reader:: history:: bridge:: site:: entry:: profile::tests:: --test-threads=1 --quiet
    nice -n 12 cargo test --locked --offline -p browser --lib $flag --features navigation-probe -- bridge::navigation:: reader::provisional:: --test-threads=1 --quiet
    nice -n 12 cargo clippy --locked --offline -p browser --all-targets $flag -- -D warnings
    nice -n 12 cargo clippy --locked --offline -p browser --all-targets $flag --features navigation-probe -- -D warnings
done
```

The [synchronous work checks](../../crates/browser/src/reader/resources/work.rs)
count actual parses, cascades, image decode attempts and layouts separately.
Expect one parse, cascade and layout plus three decodes on fresh color or reload. For
same-width Back and Forward require one parse and zero other stages.
At changed width require layout again with no further image decoding.
Check eviction after a second step, a new visit and a fragment branch.

The [traversal checks](../../crates/browser/src/reader/provisional/restore.rs)
compare three image bands using the bundled fonts, plus fresh geometry
after zoom and resize. Require fresh document identity, unchanged dispatch
counts, clamped scroll, rejected stale and foreign results, manual retry,
redirect anchor selection and branch deletion. Check substituted markup
and a real parser limit failure separately. The Rust probe exercises
the reader and bridge only. Run the Mac checks below independently.

## Native fixture replies

For B2 run `make navigation-test` on Apple Silicon, also part of
`make verify`. Require `Native fixture reply checks passed.` and the normal
self-test results. The [separate build](../decisions/064-navigation-proof.md)
places its test artifacts under `target/navigation`. Compare
`nm -gU target/navigation/Reader` with the ordinary `target/debug/Reader`.
Only the test executable should export `_reader_probe_counts` and
`_reader_probe_reply`.

1. In the [address checks](../../tests/macos/navigation/RedirectChecks.swift),
   type hosts, a query and malformed or forbidden addresses. Neither editing
   nor rejected Return should dispatch or commit. Check embedded NUL, a
   control and 4,097 bytes directly through ReaderPage.
2. Submit guide and redirect to color. Expect one then two document
   dispatches, zero then one commit. Compare the pending address separately
   with the home title, text and URL. Preserve a draft across the redirect,
   blur, resume and final delivery. Back must go directly home.
3. In the [failure checks](../../tests/macos/navigation/FailureChecks.swift),
   stop a held guide job, open guide again and release the obsolete diagnosis
   and success. Require unchanged frame generation and a cleared forward stack.
   Exercise certificate, 404, transport and refused foreign redirect replies
   against Back. Each must preserve both destinations and show a distinct
   trusted error with one dispatch, no retry and no commit. Reload explicitly,
   traverse both stacks and branch with a fragment without dispatch.

These checks use one fixture origin and offscreen controls. They do not
verify visible origin indicators, live certificate validation or search.

## Bookmark actions

Use the [offscreen controls](../../crates/platform-macos/BookmarkChecks.swift)
on Apple Silicon with cached dependencies and an isolated test profile.
Run `make native-test`, then `make release` and
`target/release/Reader --self-test`. Require
`Bookmark keyboard and stale-action checks passed.` in both.

At widths 440 and 520, save home with explicit confirmation, edit
its name via ⌘D, select Saved Tabs and return to Bookmarks. Require
no opening on an ambiguous ⌘Return or a plain Return. Retain old
Open, Rename and Remove buttons while changing the search. None can
act on the new result. Open only the current result in a fresh tab.
Dismiss an unconfirmed removal, then check the old button and a direct
confirmation cannot write. Run the private, history and storage cases
in the same test application.

## Native Library

Run `make native-test`, then `make release && target/release/Reader --self-test`
on the Mac. Require both `Library storage checks passed.` and
`Library controls passed.` before the final profile result. The
[coordinator checks](../../crates/platform-macos/LibraryChecks.swift) use a
temporary parent, reopen after clearing during an in-flight save and force
a stale edit from a second coordinator. The [control checks](../../crates/platform-macos/LibraryControlChecks.swift)
use unordered windows, a simulated key window and sheet content without
presenting a sheet. Inspect `target/library-*.png` for full keys, visible
actions, readable validation and empty states at 440 and 520 points.
Check the ordered duplicate keys and single-tab selection after reopening.

Require `Selective history removal passed.` and `History controls passed.`
in the same run. The [window cases](../../crates/platform-macos/LibraryRemovalChecks.swift)
check a shared Library, a different profile, a discarded branch, a competing
writer and uncertain sync. The [control cases](../../crates/platform-macos/LibraryHistoryChecks.swift)
use ⇧⌘L, ⌘2, a single search hit, ⇧⌘R, Esc and ⌘Return. Inspect
`target/library-remove-*.png` at 440 and 520 points in both appearances.
Check the complete address, separate Clear History action, removal scope,
stale refusal and empty result. On a disposable desktop repeat with Tab
and Space under Keyboard Navigation, then physical shortcuts. Plain Return
must never commit a removal.

For a separate visible check, use a clean disposable Mac account. Confirm
that ⇧⌘L and ⌘D follow the active ordinary window, Esc cancels and ⌘L
resumes a suspended draft. Try a 16-tab save and a 17th tab, a fragment,
an unsuccessful navigation and a private window. Restart, inspect both
preferences and review the saved list before opening just one entry.
Clear history and verify the next launch retains bookmarks alone among
the three lists. Check focus traversal, VoiceOver and the thin toolbar at
minimum width. Never run this manual check against a personal profile.

## Signed tab recovery

[ADR 310](../decisions/310-tab-resize-order.md) requires the guide
tab's loading notice to take space before its delivery. Return to
the retained tab on sibling closure. Keep the exact scroll and
visible pixel comparisons through both failure and recovery. Avoid
a delay between delivery and selection.

For B5 also run `make page-test` on the same kind of isolated Apple Silicon
test account as the [combined page](network.md#combined-page). In addition
to all earlier controls, require the [five tab operations](../../tests/page-study/TabRecovery.swift)
on stderr after accounting. Each needs a fresh child under a five-second
deadline. The Python driver requires one completion and keeps these cases
out of the timing CSV. The windows stay unordered. No profile is opened.

1. Navigate index → color → guide → Back in the offscreen reader. Bind an
   explicit Reload to operation 34. Hold the checked pixels and prepared
   scene, Stop, then deliver 35. Reject the stopped success without changing
   the new image or generation. Lay out the loading line before delivering
   35. Before both baselines, require the original viewport height after
   layout. After focus and scroll, capture a 1,024 × 400
   point region in memory and check which image the view actually drew.
2. During the next reload commit guide in a sibling tab. Require a confirmed
   exit 73 on operation 36 with no output. Check the sibling selection,
   focus and input, then the original tab's loading error and unchanged
   pixels, text, geometry, links, scroll, focus and history.
3. Request 37 explicitly. Require a new image with identical visible
   contents. With a sibling selected, retire the idle launcher that
   supplied this frame. Require XPC interruption, sibling navigation and
   input, the Reload diagnostic on the original tab and the same checks.
4. Reload explicitly through a cold, independently pinned launcher at 38.
   Require new pixels, reject late results and idle loss, traverse Forward
   to guide, Back to color and Back to index with no earlier entry.

See [ADR 074](../decisions/074-tab-recovery.md) for what the model exercises.
The [signed host](#signed-fixture-loss-and-recovery) still tests unclean
quit and manual selection separately. No production interruption claim.

## Failed reads and retry

Run `make navigation-test` and inspect `target/navigation/target/retry.png`
at 440 points. The pending line must be gone. The reason and failed
fixture key are above the retained article. The host in the field stays
readable. Require no button on a certificate refusal, no activation from
a detached button and one new dispatch from Retry. Forward must still
reach the original page. Never show rejected input in the failure label.

## Page session

Run `cargo test --locked --offline -p session` for the state machine and its
C interface. The layout test needs `cc` and checks the receipt size and
policy offset, plus the effect offsets for title, extent and band.
[Policy cases](../../crates/session/tests/policy.rs) cover all four masks
at the renderer's HTML ceiling and reject unknown or misplaced bits.
[Band cases](../../crates/session/tests/bands.rs) include stale results,
changed titles, wrong offsets and inconsistent heights. The [enumeration](../../crates/session/tests/interleaving.rs)
replays every order of three choices out of 19 from 14 stages of a load,
then 5,000 seeded walks of 60 choices. After each event the
[rules](../../crates/session/tests/support/rules.rs) require:

- no work or commit for a retired document and one cancel per opened document
- no fetch of a name outside that document's scans, and none twice
- at most one commit per document and no document opened by a reply
- unchanged address and history flags on failure
- no frame of an old size and no blank row once painting has finished

The [navigation cases](../../crates/session/tests/navigation.rs) also
check that Reload retains the exact active query but Back and Forward
skip it after departure. Cover an empty query, a redirected query,
branching and Close. The [stack tests](../../crates/session/src/history.rs)
distinguish fragments and encoded punctuation from query delimiters.

Run `sh tests/session.sh` for all orders of four choices in an optimized
build and the [service check](../../crates/session/examples/session-check.rs).
It drives the C interface with two synthetic broker examples and the
interpreted v4 renderer. Require the title and 7,372,800 matching RGBA
bytes after a redirect, one 404 image left out, typed certificate, status,
transport, policy and timeout failures with the page kept, and nine held
replies ignored after Stop, including the final raster.

The [wire 3 cases](../../crates/session/examples/session-check/windows.rs)
compare rows 256–511 with the full native frame. Resize with a reply held
and require only the new width. Reject corrupted scan and frame fields
and invalid receipt masks without a commit. Check the broker's CSP fixture
through resize. Separately inject authored HTML and each mask at the receipt
boundary to check discovered names and pixel colors in fresh guests.
Check each scan and raster effect's width, height and offset against the
outgoing packet. Both broker examples use in-memory peers. The script checks binary markers
and fails if the reader links the session or the session links the network
stack. This is not evidence for macOS, XPC or a sandbox.

### Broker receipt freshness

Run these focused checks with a C11 compiler and cached dependencies.

```sh
cargo test --offline --locked -p session --features protocol/page-abi \
    --lib --test broker_freshness --test failures --test navigation --test bands --test policy
cargo test --offline --locked --release -p session --features protocol/page-abi \
    --lib --test broker_freshness --test failures --test navigation --test bands --test policy
```

The [receipt tests](../../crates/session/tests/broker_freshness/main.rs)
call `session_broker` with readable URL and body ranges. Require zero
[Rust allocations](../../crates/session/tests/broker_freshness/allocations.rs)
on the calling thread for busy, foreign, duplicate, future and retired
successes. Confirm the counter sees allocations for current opens and
fetches. Exercise equal operation numbers across tabs, replacements
and renderer phases. Check Stop, Close, cancellation order, an undrained
fetch, a malformed current mask, one exact frame and unchanged history
flags. The counter observes this call only. Review buffer access order
separately in [the adapter](../../crates/session/src/ffi/input.rs).

The same target includes [renderer lifetime and receipt controls](../../crates/session/tests/broker_freshness/receipts.rs).
Require Busy before consuming queued effects, no stale packet copy
after acceptance, and no further discovery on malformed current receipts.
The [document replay](network.md#document-and-response-self-audit)
also exercises both scans and a native raster through this interface.

For a linked C smoke check on Linux, build with
`cargo rustc --locked --offline -p session --lib --features protocol/page-abi --crate-type staticlib`.
Compile a C11 caller against [session.h](../../crates/session/session.h)
and the debug libsession.a with `-lm -ldl -lpthread`. Start the launcher at
zero, navigate to a synthetic page and deliver a receipt before taking
Open. Expect Busy. Take Open, deliver its HTML success with mask 3 and
repeat while Scan waits. Expect Busy again. Take Scan, then repeat the
success before and after Close with its Cancel drained. Both duplicates
must be accepted without effects.

## Open File package

On an Apple Silicon Mac, `make local-file-test` runs the full signed check. It
builds a check variant with one fixed identity, signs it ad hoc and runs it without showing a window.
macOS creates two small containers for that identity under
`~/Library/Containers`. The runner never opens the reader's profile.

[Native checks](../../tests/local-file/native) replace only the open panel
and drive the real menu command, read, service, worker and window. The
[runner](../../tests/local-file/native.py) first proves that each outside
target works without a sandbox. It then runs a probe in the worker's exact
place, two packages with a changed worker and a worker without a sandbox.
That last worker is a test build whose denial check knows only an empty
folder made by the runner. The source guard keeps it out of every package.

A person must still check the real panel once. Run `make local-browser`,
open `target/local-file/Browser.app`, choose File, Open File and pick one
page. Confirm that folders and other file types cannot be chosen, that the
page works, and that nothing about it appears in Library afterwards.
Then look at the app's own preferences at once and again after ten seconds.
Neither may hold a key that starts with `NSNav` or `NSOSP`:

```sh
plutil -p ~/Library/Containers/local.browser-engine.rust/Data/Library/Preferences/local.browser-engine.rust.plist
```

The trace check searches the container during the whole run, at its end,
from a new process at once and again 15 seconds later. A finding names the
file and the kind of match, never its content. To repeat only that part on a
built package, run `python3 -B tests/local-file/native.py --loop 8 12`.

## Signed network build inventory

Run `python3 -B tests/live-path/test_inventory.py` and
`python3 -B tests/composition/test_artifacts.py` with and without Python
optimization. On the Mac, use `python3 -B tests/live-path/native.py --signed --inventory`
on an unchanged source tree for the signed offline checks. Require a
single OFFLINE INVENTORY record after all controls. Compare its source
tree, lock digest, module and role names with the build. It must name
`sockets-checks-signed`, with Network in place of Controlled.

Only if [the runbook](../trial-day.md#the-single-load) has allowed and
completed step 10, collect the final local record from that checkout
and environment with
`python3 -IB tests/live-path/inventory.py --trial <full-app-CodeDirectory-SHA-256>`.
Use the exact 64 characters from step 10. Require the trial variant and
compare all five signed files, module, source and tooling with the final
review. On any difference stop. Keep the record private. The command
does not grant access or open a page.

## Trial app checks

For [ADR 280](../decisions/280-trial-lifetime.md), run the
[readiness tests](../../tests/live-path/test_ready.py) in both Python
modes. The synthetic review, issuer results and clocks cover both
fetch times, the earliest signed expiry, equality, a backward clock,
a changed number or digest, CT review and version floors, and the
900-second launch threshold. Keep the empty real bundle refused.

For [ADR 278](../decisions/278-trial-identity.md) require the app's
64-character CodeDirectory SHA-256 to match the active CDHash prefix
in each offline inspection. The [portable cases](../../tests/live-path/test_inspect.py)
reject missing, duplicated, wrong-length, malformed and conflicting
fields. Require the empty-bundle tests to keep refusing before the
terminal prompt. Do not open a trial to test the confirmation.

These cover [ADR 244](../decisions/244-live-path-app.md). On any host run
`python3 -B tests/live-path/test_ready.py`, `python3 -B tests/live-path/test_inspect.py`,
`sh crates/platform-macos/LivePath/rust.sh --test`,
`cargo test --locked --offline -p broker --example trial-replies` and
`sh tests/network-child.sh`. On Linux also run `make network-child-check`,
which starts the real child through the service's own pool. It has no
resolver there, so it can reach nothing.

On an Apple Silicon Mac run `make live-path-test`, and
`python3 -B tests/live-path/native.py --signed` with the existing local
identity. Follow the [rules for his Mac](../verification.md#effects-on-the-mac).
The names are fixed, no window appears and nothing leaves the Mac. The run
builds three variants, inspects all five programs of each and then requires:

| Part | Requires |
| --- | --- |
| Wide page | [Two horizontal edges](../../tests/live-path/native/PanChecks.swift), no extra fetch, only the visible link opens |
| Page | Start page until the commit, pending apart from committed, one request per part, colors from all three parts, redirect, Back, reload, scroll, zoom, a link |
| Density | One frame pixel per device pixel and no notice. A costly page and a 1,500 pt window open with less detail, say so and stay inside 2,048 px. The background reaches all four corners below a short page. Colors are compared exactly in sRGB |
| Bundled pages | Six refused addresses stay refused over a web page and never reach the broker. Crossing both ways |
| Tabs | A held load in one tab neither shows in nor stops another |
| Refusals | 13 bad answers keep the page and its pixels, say the right thing, offer Retry only for an HTTP status or timeout and send one request each |
| Limits | 64 KiB of HTML and of CSS and 64 parts load. A picture past 1 MiB, or past what the page has left, is omitted and the next one still loads. A 65th picture is left out and never asked for. The services survive |
| Stop and close | At the document, at an image and at 40 moments of a short load. The child is gone within 2 s and no late page appears |
| Records | With consent on, only the bundled page is recorded. No live address or title in the records or container |
| Release | [Withhold a positive shutdown receipt](../../tests/live-path/native/ReleaseChecks.swift) after the real child ends. Require one refused raster, unchanged page, title and history, a visible notice, no second request, a retired broker and no receipts left after close |
| Control | One unplanned request ends the child and every later load |
| Restart | [Four launches of one checked replies package](../decisions/306-signed-restart.md). Require the sibling, exit codes 73 and 74 with their phase markers, explicit recovery and the same signed identities throughout |
| Single document | [Single-use control](../../tests/live-path/native/SingleChecks.swift) on a separate offline reply build. Require one opening after success, refusal or Stop, no trial Retry offer, and no new opening on reload, repeat, tab or window |
| Real child | A reserved name fails at the lookup, twice, with a clean end and usage |
| Probe | Six refusals in the child's place, with a listener that hears nothing |

The run writes pictures to `target/live-path/pictures`. Review them against
the [Field Notes captures](../design/app-reading-light.png).
