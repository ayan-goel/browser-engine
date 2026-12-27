# 235 · One picked local HTML file

**Owner approved, separate package · M5 · A03, B12, J01–J03, S01–S04 · 2026-12-23**

Ayan was asked whether the browser may open a local HTML file that he
picks, read-only, with only that file allowed and nothing else on disk.
He approved it at 2:04 PM ET on 2026-12-23. The purpose is to run the
scripts of `file://` pages. The [contract](../../SPEC.md#local-file)
records the full extent. This review came before the code.

## Shape

| Process | Grants | Sees |
| --- | --- | --- |
| Browser host | App Sandbox, user-selected read-only | The picked descriptor once, then text and pixels |
| Script service (XPC) | App Sandbox | Two pipe ends, a run number and an exit status |
| Page worker | App Sandbox, inherit from the service | Page text, input events and its own pixels |

A child spawned by the host would inherit the host's sandbox, including
its container with the profile. The service gives the worker a different
parent sandbox. The service forwards descriptors and never reads page
text. It owns the only wait on the worker, so a PID cannot be reused
between the exit and a kill.

The [script crate](../../crates/script) gains a second executable behind
the `reserved-vm` feature. It does not compile against the published
rquickjs, because it calls methods that only the [VM reservation](224-vm-queue.md)
adds. The [build](../../crates/script/reserve/build.sh) applies that reservation to
digest-checked archives in a private tree. The reader, broker and
renderer never depend on this crate.

## Threats

| Threat | Control | What remains |
| --- | --- | --- |
| Page opens the chooser or picks a file | One call site, reached only from the menu action. Replies carry pixels and numbers, no commands | A person can still be talked into opening a hostile file |
| Page reads a sibling, the profile or another file | The worker has no path and no file grant. It checks that denial before accepting text, then lowers its descriptor limit so no open can succeed | A kernel sandbox escape |
| Chosen path is a link, directory, FIFO or device | `O_NOFOLLOW_ANY`, nonblocking open and a check of the descriptor, not the path | A path through a symbolic link is refused even if harmless |
| File changes during or after the read | One descriptor, one bounded read, no reopen. Run Again uses the text in memory | A torn read shows a mixed page |
| Read triggers a cloud download | Refuse a file whose contents are not local | None known |
| Page sends data out | No network grant in any process, no fetch, submission, images or links | Timing visible to a person at the screen |
| Path leaks | No bookmark, recent document, log, title in the profile or saved tab. The panel's folder records are [refused before storage](#folder-records) | macOS may keep its own list of recent folders outside the app |
| Endless loop, jobs, heap, recursion | Reserved VM limits, a watchdog thread and a separate host deadline that kills through the service | Up to 2 s of one core per operation, 60 CPU s per run |
| Memory outside the VM heap | Document arena limits and a 256 MiB peak check | A brief overshoot between 5 ms samples |
| Malformed or late frame | Fixed header, exact run and operation numbers, exact size for the requested view. Any surplus byte ends the run | None known |
| Page imitates browser controls | The origin label and buttons are native views outside the page's rectangle | Page pixels can still look like anything inside it |
| QuickJS memory corruption | Known defects are [fixed and floored](253-script-engine.md). Assume others. The worker holds no grant, no secret and no second document | A compromised worker can lie in its own pixels and use its CPU allowance |
| Wrong worker or service | Code hash pins checked by the host and service. The worker's own denial check | Ad hoc signatures prove consistency, not a publisher |

## Window

The window belongs to [Field Notes](234-field-notes-app.md). It has no tabs,
so it follows the compact header of the main window, which has no rail
either. One 52 pt row holds the native window buttons, the plain page mark,
the origin, the status and one button. Below 720 pt the origin moves to a
second row. The origin uses the committed address style without a field
around it, because a field would invite editing. Stop reasons use the main
window's notice line, and Run Again takes the place of Stop. See a
[running page](../design/app-local-light.png) and a [stopped
one](../design/app-local-stopped-dark.png).

A pine rail with only a file name was rejected. It would spend 232 pt on one
label and suggest tabs that this window must not have.

## Folder records

AppKit's open panel stores the last folder in the app's preferences. The
first version removed those keys once the panel closed. A removal does not
undo a write. The preferences daemon can write the first change after a
quiet period within milliseconds and replace the file about eight seconds
later. A picked file's folder could stay in the app's container for that
long, or longer after a power loss.

The package now [refuses these keys](../../crates/platform-macos/LocalFile/PanelRecords.swift)
where UserDefaults receives them. It replaces one public Objective-C method
in this package only. If that fails, the command stays off. Removal remains
as a second step for records from an older build or another route.

Observing the keys and removing them faster was rejected, because it keeps
the same race. Editing the preferences file was rejected, because the
daemon owns it. The cost is a process-wide method replacement that needs
review on each macOS update. A direct CFPreferences write bypasses it. Only
a person can close the real panel, so its own route is still unconfirmed.

## Limits of the grant

macOS attaches the read right to the host process and offers no call that
certainly withdraws it before exit. The host releases the scoped right
after the read and has no code path to a second one. A compromised host
could reopen that one file until it quits. The worker never can.

## Alternatives

- **Use the ordinary worker.** Its two counters can be bypassed
  ([ADR 034](034-job-admission.md)). Refused.
- **Commit patched QuickJS sources.** Large, and hides the small change
  among vendored files. Patch pinned archives and refuse any drift.
- **Run the VM in the XPC service.** The host cannot kill a service, so a
  native loop would outlive Stop.
- **Add the grant to the shared entitlement file.** About twenty other
  recipes sign services and test hosts with it. A separate file keeps
  every one of them unchanged.
- **Open the file in a tab.** Tabs feed history, saved tabs and
  bookmarks. A separate window has no route to any of them.
- **Stop on the first script error**, as the [document study](228-offline-document.md)
  does. Real pages often carry a harmless error. Count and show it.

## State and reversal

The grant ships only in the separate local file package. The ordinary
`make browser` package keeps its single sandbox entitlement and has no
menu item. Changing that default is a further step for Ayan. S1–S3 stay
open for public pages. To revert, remove the package recipe, its
entitlement file and the `reserved-vm` executable. No stored data,
profile format or dependency changes.

[ADR 272](272-inline-script-policy.md) records the later public script approval. The static path and existing process grants remain unchanged.
