# 140 · The five signed executable files

**M4 · A03, S01–S04 · Optional local evidence**

[ADR 105](105-audit-scope.md#signed-build-and-closure) identifies a gap
between compiler inputs and a particular signed run. Capture a separate
record for the ordinary, probe-free [development composition](096-signed-pages.md).
Use the same runtime and negative controls as before. Keep the evidence
collector outside the application. No change to the child, service,
signing requirements, grants or build flags.

## Observation

Require a clean staged source snapshot before the build and compare
its tree before and after running. Bind the release profile, lock digest,
tool versions, renderer module and all five signed arm64 files in the
[report](../../tests/composition/artifacts.py). A fresh source archive
excludes build outputs from earlier runs. Verify the signatures, roles,
grants and nested pins before reporting. The development identity is
used for the approved local check only.

The browser, launcher and broker services and both tools are thin arm64
files. Compute SHA-256 of each whole executable, including its signature.
Use the declared Mach-O install names to record only direct system
libraries. Refuse relative names or unexpected paths instead of logging
them. Compare the complete Wasm bytes against each signed file. Expect
one occurrence in Raster alone. Repeat after the ordinary page, image
and recovery checks and both [mismatched callers](107-composed-pins.md).
Never include account or certificate identifiers, build UUIDs, hostnames,
user paths, signature details or raw compiler diagnostics in the record.

## Scope

A fresh build UUID and signature can change executable hashes. These
identify a particular observation. Do not treat them as golden values
for future builds. Comparing only source or guest hashes would lose
information about the particular packaged files. This adds two reads of
each executable and extra tool invocations to an opt-in test.

The check assumes a trusted checkout, caches, configuration and toolchain
throughout. It cannot establish an independent audit, prove that a file
could not change between reads, enumerate dynamically loaded code, show
that the bytes executed or qualify a distribution. The controlled broker
uses fixture peers. No live trust or launch gate changes.
