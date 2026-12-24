# M2 shell evidence at `0f30be3`

**2026-12-22 · Open.** The [checklist](gates.md#m2--shell-and-privacy) tracks
the [current cases](verification.md#daily-workflow-cases). Compare the
[original specification](https://github.com/ayan-goel/browser-engine/blob/e3d33ea/SPEC.md#browser-behavior)
and [case table](https://github.com/ayan-goel/browser-engine/blob/e3d33ea/docs/verification.md#daily-workflow-cases)
with `git diff e3d33ea 0f30be3 -- SPEC.md docs/verification.md`.
B1–B5 and P1–P2 retained their test wording. [ADR 013](decisions/013-one-engine.md)
retired the alternate host and its callbacks. [B6](../SPEC.md#milestones)
moved to M4 static and M6. Search setup, media and full session continuity
remain outside the demonstrated subset. [ADR 036](decisions/036-broker-authority.md)
excludes live scripts, login, submissions and downloads.

**After this snapshot.** The [pending address line](progress.md#provisional-addresses),
[cross-window clear](progress.md#clear-recently-closed-tabs),
[individual history removal](progress.md#remove-one-history-entry) and
[reader action controls](progress.md#reader-action-controls) now have
offscreen native evidence. [Signed tab recovery](progress.md#signed-tab-recovery)
connects premature exit and idle launcher interruption to the reader that
displays the checked fixture pixels. The [desktop evidence](progress.md#desktop-shell-evidence) closes S1 host
and most of B1. The original findings below describe `0f30be3`.
Use the [gate checklist](gates.md) for current remaining checks.

[The attended run](progress.md#attended-desktop-checks) subsequently
verified visible B1, B3 and B4 workflows on the Mac. Both displays used
the same scale, so the physical change of backing scale remains open.

## Acceptance and integration

B1 lacks desktop evidence. B2 lacks the pending destination in chrome.
P2 has an unresolved [reopen gap](#p2-clear-and-restart) against the
original requirement. B3–B5 and S1 have component evidence. Keep their
integration checks open. The fixture cases do not require live services,
a production renderer or real transfers.

- **B1** [Shortcut dispatch](../crates/platform-macos/ShortcutChecks.swift)
  overrides the key window. [Text tests](../crates/platform-macos/TextChecks.swift)
  press a link directly and copy to a unique board. Neither observes visible
  focus, real paste, spoken order or a backing-scale transition. Run the
  [desktop sequence](verification/shell.md#native-shell) in a disposable session.
- **B2** [The bridge](../crates/platform-macos/ReaderBridge.swift) copies
  `pending`. [ReaderPage](../crates/platform-macos/ReaderPage.swift) uses it
  for cancellation. [ReaderWindow.present](../crates/platform-macos/ReaderWindow.swift)
  never displays it. The [redirect test](../tests/macos/navigation/RedirectChecks.swift)
  reads a snapshot. Add assertions against trusted controls while the two
  deliveries are held. Expect guide then color as pending, home as committed
  on blur, the draft intact, then color on leaving the editor after commit.
  Require no stale indicator after Esc, replacement or failure.
  Check B09 for a safe failed destination and recovery action. [Failure tests](../tests/macos/navigation/FailureChecks.swift)
  check reason strings and reload of the preserved page.
- **B3–B4** The [standalone action tests](progress/2026-12-22-native.md#offscreen-action-workflows)
  meet synthetic policy checks with [injected events](../tests/macos/actions/workflow.rs).
  They cannot establish that a real selection or gesture caused the grant.
  Exercise the remaining visible routes in a separate fixture build per
  [ADR 055](decisions/055-fixture-actions.md). Keep chooser data in memory.
  OS quarantine, Finder and disk cleanup studies do not apply to this model.
- **B5 and S1 host** The [signed run](progress/2026-12-22-native.md#signed-fixture-loss-and-recovery)
  demonstrated explicit reload and, after abrupt exit, lazy selection. The
  [driver](../tests/macos/recovery.py) reaps a helper. The host prepares
  its own scene. The [separate frame study](decisions/063-controlled-page.md#native-reader)
  cannot connect that death to the displayed pixels. Test loading and idle
  loss on one shell-owned fixture path. Repeat the [denials](../tests/macos/AccessChecks.swift)
  with working [controls](../tests/macos/control/main.swift) on the actual
  host path. The [signed test identity](../tests/macos/host.mk) differs from
  Browser.app. Matching entitlements alone cannot demonstrate its behavior.
  Require EPERM or EACCES for external document and profile read and
  write opens plus IPv4 loopback connect and bind.
  Production isolation and broker deployment have separate M4 gates.

**Original scope still unproved.** B10 called for saved titles, title and host
search and individual history deletion. The [profile](../crates/browser/src/profile.rs)
stores explicit bookmark labels, searches visit keys and clears all visits.
B12 called for allowed new windows in the same privacy context.
The [model](../crates/browser/src/actions.rs)
denies all pop-ups. P01 included active tab, zoom and scroll in sessions.
[Saved Tabs](decisions/044-native-library.md) stores ordered keys for one
window. Keep these differences explicit in any everyday-use claim. Do not
expand capture or grant authority to match the older design.

## P1 application destinations

Reviewed ordinary launch and self-test separately. The
[normal dependency tree](../crates/browser/Cargo.toml) contains browser,
engine, resources and inflate. No additional app-owned browsing log,
telemetry writer or restore file was found in these sources or the Swift host.

| Destination | Evidence and limits |
| --- | --- |
| Application Support | [Launch](../crates/platform-macos/main.swift) shares one ordinary [Library](../crates/platform-macos/LibraryStore.swift). Under `local.browser-engine.rust/OfflineReader`, [storage](../crates/browser/src/profile/storage.rs) creates `pending` exclusively at 0600 and renames it to `records`. The signed app uses its container. The development executable uses the account’s Application Support. |
| Visits, bookmarks, preferences and restore | [Address transitions](../crates/platform-macos/ReaderTab.swift) feed ordinary visits. [Validation](../crates/browser/src/profile/input.rs) admits only exact fixture keys. The [codec](../crates/browser/src/profile/codec.rs) stores flags, revision, numeric keys, explicit labels and framing. No draft, query, fragment, page text or automatic title field. |
| Private state | [ReaderWindow](../crates/platform-macos/ReaderWindow.swift) withholds Library, refuses private reopen, stops work and clears tabs on close. [Native dispatch](../crates/browser/src/profile/native.rs) rejects private mode before reading fields or opening the store. Window and [sheet](../crates/platform-macos/LibrarySheet.swift) restoration are off. [Library search](../crates/platform-macos/LibraryView.swift) disables recents. |
| Diagnostics | [Self-tests](../crates/platform-macos/main.swift) print results to stdout and failures to stderr. [Storage errors](../crates/browser/src/profile/storage.rs) discard I/O details. Ordinary [Library errors](../crates/platform-macos/LibraryActions.swift) use fixed messages. |
| Captures and exports | [Reader](../crates/platform-macos/ReaderChecks.swift) and [Library](../crates/platform-macos/LibraryControlChecks.swift) PNGs under `target/` capture synthetic test views. [Explicit Copy](../crates/platform-macos/ReaderFind.swift) can put text on the system clipboard, which may outlive a window. |

The [signed relaunch](progress/2026-12-21-shell-integration.md#signed-profile-relaunch)
used an injected random test root. [Private guide and color](../tests/macos/ProfileWindows.swift)
left ordinary bytes unchanged. [Checks](../tests/macos/RelaunchRecords.swift)
verify decoded lists in the committed profile and scan both files for
the ordinary label and private marker. Numeric IDs could evade a string-only scan.
[The driver](../tests/macos/verify-host.py) checks both captured host streams
before reporting failure. This covers the fixture’s app-owned destinations.
No scan of system logs, crash reports, backups, pasteboard history or a
personal container is needed for P1. No OS-wide erasure claim.

## P2 clear and restart

[Crash tests](../crates/browser/src/profile/storage/restart.rs) cover exits
before and after rename and failure of the final sync. [Native recovery](progress/2026-12-22-native.md#native-library-recovery)
covers explicit reload without retry. The [v1 decoder](../crates/browser/src/profile/codec.rs)
refuses other versions. Record migration interruption as inapplicable to v1
and untested, never as passed. Power-loss testing is a separate study.

[Original P04](https://github.com/ayan-goel/browser-engine/blob/e3d33ea/SPEC.md#data)
also included matching reopen entries. The [current clear](contracts/shell.md)
drops visits and saved tabs. [LibraryStore](../crates/platform-macos/LibraryStore.swift)
retires queued visits but has no path to invalidate each ordinary window’s
`closedPage`. Test two ordinary windows sharing a temporary Library. Enable
history and Saved Tabs, bookmark home and open guide in a new tab in each.
Close both guide tabs, clear during a save, await acknowledgment and try
⇧⌘T in both windows. Require no cleared tab to return, the bookmark to survive
and a later eligible close to work. This gap is from source review. The
existing signed restart cannot detect a retained in-memory page.

## Focused M2 runs

Use the [case checklist](gates.md#m2--shell-and-privacy) and record the
revision and environment for each run. Start with the portable suite.

```sh
export CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true
cargo tree --locked --offline -e normal -p browser
sh tests/single-engine.sh
shasum -a 256 -c tests/fixtures/SHA256SUMS
cargo test --offline --locked -p browser --lib
```

For P1, repeat the source inventory on the normal dependency tree. Follow
callers and check build flags and test-only paths for each match.

```sh
git grep -nE 'FileManager|write\(|print\(|standard(Error|Output)|[Ll]og\(|Logger|UserDefaults|[Rr]ecents|isRestorable|Pasteboard|\.general' -- crates/platform-macos
git grep -nE 'std::fs|OpenOptions|File::|print(ln)?!|dbg!|log::|tracing::|stderr|stdout' -- \
  crates/browser/src crates/engine/src crates/resources/src crates/inflate/src
```

For a Linux P2 cross-check, trace only the compiled test and its children.
Inspect the local trace without publishing paths. Check exclusive creation
of `pending`, rename to `records`, one abandoned stage, one expected pipe
sync error and no network calls.

```sh
test_binary=$(cargo test --locked --offline -p browser --lib --no-run --message-format=json |
  python3 -c 'import json, sys
[exe] = [e["executable"] for e in map(json.loads, sys.stdin) if e.get("executable")]
print(exe)') || exit 1
TMPDIR=$(mktemp -d) || exit 1
export TMPDIR
strace -f -qq -e trace=%network,openat,rename,renameat,renameat2,fsync \
  -o "$TMPDIR/restart.trace" "$test_binary" profile::storage::restart --test-threads=1
```

On a logged-in Apple Silicon test Mac with cached dependencies and the
[Wasm target](verification/renderer.md#interpreted-worker), use
`make native-test navigation-test fixture-actions-test actions-shell-test` for B1–B4. For
B5, P1–P2 and S1 host run the [signed suite](verification/shell.md#signed-native-host) once
with its local controls. It also builds the ordinary app. Check the same
build without relaunching the signed probes.

```sh
make signed-host-test
target/release/Reader --self-test
codesign --verify --strict target/Browser.app
codesign -d --entitlements - --xml target/Browser.app
otool -L target/Browser.app/Contents/MacOS/Browser
```

Require only App Sandbox and review all direct dependencies against the
[single-engine boundary](decisions/013-one-engine.md). Record both bundle
identities. The [source audit](#p1-application-destinations)
explains which destinations to recheck. None of these commands requires
personal input or a public connection. For B5, pair this with
[`make page-test`](verification/shell.md#signed-tab-recovery) in a fresh
temporary checkout. B5 manual recovery means explicit
Reload, which the test can invoke. Desktop checks need an isolated display
session and a tester or equivalent authorized automation. They do not
require the owner to operate the browser.
