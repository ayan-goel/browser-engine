# 244 · A trial app that joins the address bar to the page session

**2026-12-24 · M4 · A03, B06–B09, F02–F03, N01–N05, S01–S04 · Offline build, network recipe locked**

This covers items 17 to 20 of the [first load list](../first-load.md#3-the-page-and-the-app).
It adds one separate app target. `make browser` and `make local-browser`
build the same programs as before and refuse every web address. No build that
can be made today holds a network permission, and nothing here was signed or
run with one. The final go stays with Ayan.

## Two halves in one tab

The [trial target](../../crates/platform-macos/LivePath/build.sh) compiles
Field Notes with `LIVE_PATH`. Each tab keeps its bundled reader and can gain
one [page session](095-page-session.md).

| Submitted text | Who takes it |
| --- | --- |
| A public HTTPS address, as the [offline classifier](072-entry-policy.md) judges it | The page session |
| Anything else | The bundled reader, which opens its own pages and refuses the rest in its own words |

The [joint](../../crates/platform-macos/LivePath/LiveTab.swift) shows one
snapshot, so the address row, notice, Stop, Retry, tab rail and window title
need no second version. The old page, address, title and history stay until
the new page commits. A failure shows [our own words](../../crates/platform-macos/LivePath/LiveFailure.swift)
and the origin and path, never a query. Retry appears only when the session
offers it, and never for a certificate.

**The session runs on the main thread.** Stop and Close then take effect
before any answer still on its way, with no second rule about which one won.
Waiting, pipes and drawing happen elsewhere. The cost is copying one frame,
up to 16 MiB, on that thread. Running it on its own queue was rejected. The
window could then show a stop while the session committed.

**One [owner](../../crates/platform-macos/LivePath/LiveHub.swift) holds both
services** for all windows, because the renderer needs rising numbers across
tabs and the broker needs its global limits. It releases the broker child
before asking for the first pixels, as [ADR 096](096-signed-pages.md) requires.
An unconfirmed release closes the broker until the app is reopened.
[ADR 305](305-confirmed-release.md) also requires a positive result
for that document before the painting queue may ask for any pixels.

**Crossing between the halves starts a new history.** Back from the first web
page does not return to a bundled page, and a bundled page opened from a web
page has no way back. Joining both histories would need a third history that
orders them. That is not worth it for a one-page trial.

**Records.** A web address is never saved. The [record format](024-offline-profile.md)
holds only bundled pages, so history consent, saved tabs and bookmarks cannot
include one. A tab that shows a web page cannot be reopened after closing.
Private windows have no records at all.

A page is pixels only. Find, selection, page text for VoiceOver and keyboard
link focus need fields that the [page packets](101-session-v4.md) do not carry.
[ADR 249](249-crisp-pages.md#find-selection-and-voiceover-text) lists them. It also
made pages sharp on a 2× display and when zoomed.

No control or layout was added, so no new mockups were made. The address
field's hint reads "Enter an address". The status label still says Offline,
which is true of every build that can be made today.

## Three broker children

[One script](../../crates/platform-macos/LivePath/broker.sh) stages the
broker service with exactly one child.

| Variant | Child | Purpose |
| --- | --- | --- |
| `replies` | [Compiled replies](../../crates/broker/examples/trial-replies.rs) | N2 and N3 through the app |
| `sockets` | The [real network child](093-live-broker.md) | Shows that it starts under the same launch and can reach nothing |
| `access` | The existing [denial probe](129-composition-access.md) | Six refusals in the child's exact place |

The network child now installs the [worker limits](236-worker-contract.md)
before it opens evidence, claims sockets or reads a request, and refuses to
start if that fails. It runs behind the same pool, so the launch check, 3 CPU
seconds, 256 MiB, final status and usage apply to it as to the other child.

Every compiled page has a [ledger](../../crates/broker/examples/trial/ledger.rs)
of its exact requests in order. A retry, another host or a wrong role ends the
child without an answer, and the app admits no later page. One page breaks its
ledger on purpose, to prove that this is noticed. Its page has the shape of
the [candidate](../first-load.md#candidate-first-page), but we wrote every
byte. Nothing was copied from that site.

## The locked recipe

[`activate.sh`](../../crates/platform-macos/LivePath/activate.sh) would build
the child with both trial switches and seal one program, the broker service,
with [`com.apple.security.network.client`](../../crates/platform-macos/LivePath/Broker.network.entitlements).
The app, renderer service and both workers keep their exact grants. The child
inherits the broker's sandbox, so it is the program that would connect.

The [lock](../../crates/platform-macos/LivePath/ready.py) runs first in every
script that could build, seal or open the trial. It needs all of these:

1. One exact page address, without a query.
2. A bundle that is byte for byte what the [bundle tool](../../maintenance/trial/bundle.py)
   prints for that page. It is `None` today, so the lock fails here.
3. That clean, exact commit.
4. The private evidence folder with exactly three files that match the
   digests in the bundle.

The lock proves readiness, never approval. [`open.sh`](../../crates/platform-macos/LivePath/open.sh)
shows the page, commit and app digest and needs a person at a terminal to
type part of that digest. There is no option that skips this. It then marks
the folder as used, so the lock refuses a second load.

A [guard](../../tests/live-path/guard.sh) refuses any recipe that starts
these scripts, another reader of the network grant, or trial flags in an
ordinary recipe. The older [network guard](../../tests/network-child.sh) now
allows one named grant file instead of none.

## Alternatives

- **Add the session to the ordinary browser behind a setting.** One mistake
  would then reach the browser he uses every day.
- **A new small window for the trial.** It would not exercise the address
  bar, Stop, tabs or privacy rules that the gates ask about.
- **Keep the grant out of the repository.** Then its first review would be on
  the day. Written down, it can be read and tested now.
- **Let the lock check for an approval file.** Any program can write a file.

## Limits

- The compiled replies run through the controlled driver, not the system
  resolver or real sockets. Those still need [the day's checks](093-live-broker.md#what-activation-still-needs).
- The marked folder and typed digest stop mistakes. A person who edits the
  scripts can get around both.
- The [page packets](101-session-v4.md) carry only plain local names. A sheet
  or image named by a full address or with a query is left out, even on the
  same site. A link to `/`, to another site or with a query cannot be clicked.
- The engine does not lay out `<table>` rows yet, so the synthetic table shows
  its cells in running lines. The candidate has a table too.
- N2, N3 and the gates stay open until they pass on the final build.

[ADR 278](278-trial-identity.md) requires the full app signing digest and another inspection after confirmation.

[ADR 293](293-static-script-guard.md) checks for accidental inclusion of the script bindings in the static trial.

[ADR 301](301-trial-signing-consent.md) records conditional permission to prepare and sign before asking for the exact load.

[ADR 309](309-trial-operator.md) restricts the live trial to one document across all windows.
