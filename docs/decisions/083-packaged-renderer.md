# 083 · Packaged offline renderer

**Development build · 2026-12-22 · M4 · A03, S01–S03**

Use a second build of the reader with the normal browser identifier and
sandbox. An explicit diagnostic exits before AppKit or Library setup.
It accepts no URL, document, path, module or executable argument. A
separate build keeps the ordinary three-page reader independent of a
Wasm toolchain and avoids adding a dormant service to the default app.

## Isolated work

[Package](../../crates/platform-macos/Renderer/package.sh) a hardened,
sandboxed XPC launcher and an inheriting tool. Build the ordinary
[interpreter](../../crates/isolator/src/main.rs) with just the embedded
feature. Keep the study's denial module, access checks, marker, paint
checkpoint and deliberate failure paths outside that tool.

Only the launcher holds the three sealed requests. Only the client holds
the reference replies. The serial service selects an exact mode, tab,
document, request and bounded reply size for each step. Failures consume
the session. The [shared spawn code](../../crates/platform-macos/Renderer/Launcher/Child.c)
supplies only private pipes, null stderr, an empty environment and a
neutral working directory. A successful ordinary operation requires
clean exit, positive CPU time up to three seconds and a positive Darwin
peak up to 256 MiB from wait4. The child restricts file growth, sets
its CPU limit before input, checks getrusage at entry, during work and
before writing, and enforces a five-second wall deadline. The parent
checks elapsed time separately through complete reply comparison.
Sampling requires the wrapper thread to run. It cannot prevent every
short-lived peak. No private sampler is linked into this package.

## Identity and scope

The [study signing checks](050-launch-identity.md) still apply. A direct
attempt to read the enclosing app's code signature from the sandboxed
service failed with errSecCSBadBundleFormat. The executable returned
EPERM. Keep that restriction. The client identifier and signed build
UUID are an explicit local-build assumption. They are copyable. There
is no runtime downgrade from a failed pin. The app pins the service,
which pins the tool before each spawn.

A qualified publisher identity and protection across validation and
spawn remain open. The three sealed exchanges cost extra package space
and do not demonstrate independent discovery on new input, user-driven
cancellation or ordinary tab delivery. Keep external denials in the
separate study. Do not infer production denials from matching grants.
No public activation, signing account use or release authority.

## Delivering the raster to its tab

Revision 0.54 adds a separate [offscreen check](../../crates/platform-macos/Renderer/PackagedTab.swift)
in the packaged app. Attach the isolated result to the existing Rust
fixture job. Hold the job off-main through the XPC exchange, compare the
full raster and copy the checked child pixels. Only then prepare the
trusted fixture's ordinary metadata. This duplicates local work for the
bundled page but preserves the real navigation and history checks. It
does not authorize native handling of untrusted document bytes.

Keep the image private to that job until Rust accepts delivery. A failed
render leaves the job unprepared and preserves the prior page. A stopped
or closed job cannot change even a reopened tab. Once admitted, only
that image may draw the isolated article. The fixed 1,024 point viewport
and unit zoom match the sealed operation. The ordinary app has no such
route. These checks hold a completed delivery. They do not demonstrate
cancellation or reaping during a running job.
