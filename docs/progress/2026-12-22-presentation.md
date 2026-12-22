# Signed presentation · 2026-12-22

## Signed reader presentation

**2026-12-22 · Revision 0.32 · M2/M4 · A03, B2, B5, D01, N01–N02, R08–R09**

The signed study now presents [checked pixels](../decisions/063-controlled-page.md#native-reader)
in the existing native reader. It verifies stale, duplicate, background
and retained-close delivery, final address, tab title, scroll and closure.
The earlier comparison dropped the pixels after validating them.

**D01.** Reviewed the existing dark reader capture, Chrome's appearance
controls, [Safari's separate tabs and address](https://support.apple.com/guide/safari/customize-the-safari-window-ibrw1012/mac)
and [Apple's toolbar guidance](https://developer.apple.com/design/human-interface-guidelines/toolbars).
Applied the frontend and Blob designs guidance to two local HTML mockups.
Fitting the full 1,800 px frame shrank the article to an unreadable column.
Fitting the viewport width retained its margins and left the URL in trusted
chrome. Reviewed both native captures. The first end capture clipped the
return link above a blank viewport. Using the last painted edge fixed it.
The test now checks the complete return-link span at the final offset.

Linux passed the portable page comparison and four adapter tests. On
arm64 macOS 27.2.1 `make page-test` passed 30 children and all signing
and packet checks. Six receipts and three replies matched in 370.133 ms
on the last run, excluding presentation. The window stayed offscreen.
The fixed raster supports scroll and tab changes only. Link activation,
text semantics, live loading and ordinary application routing remain open.

## Checked frame ownership

**2026-12-22 · Revision 0.31 · M4 · A03, R08–R09, N01–N02, S02**

The [test owner](../decisions/063-controlled-page.md#presentation) retains
a complete verified address and frame until the next operation or release.
A separate static archive would link the Rust runtime twice. Include the
ordinary reader symbols in the test host archive only.

The Linux adapter suite passed all four checks. The portable service test
saw no borrowed frame during any of the nine exchanges. After commit,
the URL and all 7,372,800 pixel bytes matched the reference, and a later
rejected call retired the borrow. Native presentation remains separate.

## Combined Swift build

**2026-12-22 · Revision 0.28 · M4 · A03, F02, N01–N02, S01–S03**

The two XPC interfaces originally shared the filename `Study.swift`.
Swift refused both inputs in one module. The broker interface now lives
in `BrokerStudy.swift` so both test builds use the same source directly.

On arm64 macOS 27.2.1 the combined client passed Swift type checking and
`make page-test`. Six broker receipts and three independently launched
renderer replies matched in 374.004 ms, including intervening refusal
controls. Rows 28–30 took 130.292, 25.356 and 216.536 ms in this run.
All three launcher signing controls and external access checks passed.
The client used only the signed styled fixture. Production shell wiring,
public transport and independent isolation review remain open.

## Signed page client

**2026-12-22 · Revision 0.27 · M4 · A03, B06–B09, F01–F04, N01–N02, S01–S03**

The [combined test client](../decisions/063-controlled-page.md#combined-client)
keeps the launcher and broker in separate services. The renderer request
now comes from broker deliveries and verified scan results. The signed
build's reference bytes are only comparison inputs. Keep the standalone
studies to isolate setup failures.

On Linux the [portable path](../verification/network.md#combined-page)
delivered HTML after a redirect, one sheet, PNG, JPEG, GIF and one local
404 through the controlled child. Three fresh interpreted processes
matched all request and reply bytes, including the full frame and link
geometry. A Linux `strace -f -qq -e trace=%network` of the portable
driver and its children reported no network calls. Both adapter
configurations rejected mixed tab settings. Linux `make check` passed
451 Rust tests and all fixture, format, Clippy and documentation checks.
The first attempt lost Mac access before compilation. See the
[combined run](../progress/2026-12-22-presentation.md#combined-swift-build) for subsequent evidence.
Public loading stays disabled. No new privileges or production executable changes.

## Controlled page driver

**2026-12-22 · Revision 0.26 · M4 · A03, F02, N01–N02, S02**

[ADR 063](../decisions/063-controlled-page.md) connects the fixed action
sequence to the host receipt validator. A separate static library keeps
these test controls out of the app. The three Linux adapter checks passed
for packet capacity, one complete nine-step exchange and terminal
rejection of stale, misordered, oversized and malformed input. The native
renderer supplies only the test oracle. No XPC or public run in this slice.

The preceding `9e1f7f7` tree passed 450 Rust tests in Linux `make check`.
On arm64 macOS 27.2.1 `make verify` passed 454 Rust tests including the
standalone broker bridge test, the host and profile recovery cases,
signing controls and the separate launcher and broker studies. All 514
tracked files matched the development tree.

## External raster receipts

**2026-12-22 · Revision 0.25 · A03, R08–R09, N01–N02, S02**

[PendingFrame](../decisions/060-document-receipts.md#external-launcher)
holds an expected address, operation and viewport while a controlled
launcher carries the bytes. It consumes one response. The pipe driver
retains its existing supervision and uses the same final commit check.
All six document tests and strict protocol Clippy passed on Linux. The
new case rejected ten changed header, shape and opacity fields, a short
reply and a surplus byte. No new authority or native activation.

## Document receipts

**2026-12-22 · Revision 0.24 · A03, B06–B09, F02, N01–N02, S02**

The [controlled driver](../decisions/060-document-receipts.md) now retains
the broker document identity through both scans and the final raster.
The old pixel comparison switched to an unrelated test tab. Deliver a
checked frame with its final address only to the matching current operation.

Linux Rust 1.88 passed all 159 resource, broker and protocol tests, including
five new document cases. Stale replies, duplicate deliveries, wrong roles,
foreign origins, partial discovery and a rejected child produced no invalid
commit. The isolated release run delivered four dependent resources, one
missing image and the redirected document address. All three comparisons
matched 7,372,800 RGBA bytes and the return link. Strict Clippy, formatting,
source guard and link checks passed. This uses trusted fixture paths on
private pipes. Real shell presentation, user input and public access remain
outside this check.
