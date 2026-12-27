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

## Cold build at `2b9f6ae`

The [signed record](../../tests/composition/arm64-2b9f6ae.json) identifies
the private verification bundle for
`2b9f6ae7a0a9fcca376e1b154e96588f685f6896`. Its source tree was
`828b46c1e205540bc325fec8ce36dfac0c7eab5b`. The captured JSON line
including LF had SHA-256
`3ed12a18493af85a91aaba6374b9a9031efb392bf0a7ba7d205774750cdf5f07`.
Both hashes and the lock digest were checked again on Linux.

Each Swift role listed 11 direct system imports including Foundation,
Security and the Swift runtime. Controlled and Raster listed libSystem
and libiconv. Load commands do not show which functions executed.
The 3,192,893-byte guest appeared once in Raster alone.
The record covers only this synthetic build. A later revision must
capture its own package and library inputs.

## Combined build at `fb22b50`

The [second cold record](../../tests/composition/arm64-fb22b50.json)
identifies tree `b20bf7c77717d0d92d039589c049f645d9511f5b` at
`fb22b5093d5c28562b5ba2196e015c718439f15d`. The JSON with LF had
SHA-256 `9e6a8428022b9fa90a2d522567367d5b73b57ee34009a7bc20ec5992c38fa66a`.
The five direct link sets and Cargo lock digest matched the earlier
record. The new 3,192,003-byte module appeared once in Raster.
Its digest differs from the [independent compiler replay](139-apple-inputs.md#combined-renderer-replay)
which explicitly remaps paths. The signed run used the ordinary release
recipe. The client and both service controls passed on the same Mac.

## Combined build at `15882cb`

The [signed CSS record](../../tests/composition/arm64-15882cb.json)
identifies source tree `fbecd9d652f630c377064d4f59341992d1a7db5f`.
The JSON line including LF had SHA-256
`9ad86cb5fcf5a938d0d2dc4c2bb64a83af89e4a8e4158c3699c1490006a9f33d`.
The five direct link sets, lock digest and tool versions matched
`fb22b50`. Raster alone contained the full 3,225,499-byte guest. The
signed two-window comparison matched 2,097,152 RGBA bytes and both
services rejected the wrong caller. This was the ordinary composition
before the separate paint study changed its first pause.

## Combined build at `0fd6c6e`

The [third combined record](../../tests/composition/arm64-0fd6c6e.json)
covers tree `6978e3982f9f7284bfeb330a8f9a97d256b9717a`. Its SHA-256
including the newline was
`e6d559400778c2828b89e1543ccc3dbbf1173c755ea01079f53e29e2bb911b4e`.
The tool versions, lock and direct imports matched `15882cb`. The ordinary
3,265,848-byte guest was present once in Raster alone. Both signed caller
controls and the two-window session passed. This observation preceded
the test-only v2 and v4 pause changes.

## Combined build at `4373216`

The [signed line-layout record](../../tests/composition/arm64-4373216.json)
identifies tree `ff5f54381b9a807bb314dcf2e29c52724394f8ef`.
The JSON with LF had SHA-256
`d65fe0276b0e931593e7170b977231cdab927fefa29b48129763c0ac470a1e44`.
The five roles kept the direct dependencies, lock and tool versions
of `0fd6c6e`. The 3,292,562-byte guest appeared in Raster only. The
ordinary development-signed session passed with both caller controls.
The [team constraint copy](168-team-seal.md) is a separate test.
This capture preceded the change to the two test-only pauses.

## Combined build at `cb13957`

The [signed layout report](../../tests/composition/arm64-cb13957.json)
identifies tree `4b12919356cfeabd18a8f05bc94a53424fc0f8af`. SHA-256
including the newline was
`257fc40df9c04d16aba516cc95d5254b3e1cfadb24fb1c2c2d7ad0466b614f95`.
Direct imports, tool versions and the lock matched `4373216`. Only
Raster contained the 3,391,344-byte guest. Both caller refusals and
the two-window session passed. The [embedded XPC study](169-xpc-raster.md)
uses its own build and identity. This report does not cover that study.

## Combined build at `61ae755`

The [signed display record](../../tests/composition/arm64-61ae755.json)
identifies tree `145ad970486a825e88369a7ed3f77ae079ca9a07`. Its
SHA-256 including the newline was
`ca69f5df2406e7a65e637e38e6862b709d8745033f0d01ee6d3eab38315e25da`.
All five roles retained their direct imports, tool versions and lock
from `cb13957`. Only Raster contained the 3,425,319-byte guest.
Both signed windows matched their expected frames. The broker and
launcher refused the mismatched callers before commit. A stopped reply
could not replace the frame. Style policy and Back restoration passed.

## Combined build at `19b5be5`

The [nested layout record](../../tests/composition/arm64-19b5be5.json)
identifies tree `b649fc423c59ad123e94f1daf9ff1fcd9abe818a`. SHA-256
including the newline was
`7296985971d1c24beef78dc45a467c9c87ed5ae7204a73145d072d74d7cd0ad1`.
The five roles kept the direct dependencies, tool versions and lock
of `61ae755`. Only Raster contained the 3,425,745-byte guest.
Both windows and mismatched caller refusals matched. This capture
predates the change to the two study-only paint positions.

## Combined build at `88ac377`

The [position and float record](../../tests/composition/arm64-88ac377.json)
identifies tree `7f7c52fc46b502524f9ca30c561000978c2a551e`. SHA-256
including the newline was
`f6d772a199e0a7589b34770ae63b9eb212535f829df2959c83c8113a8f3e487f`.
The five roles kept the direct imports, tool versions and lock
from `19b5be5`. Only Raster contained the 3,487,162-byte guest.
Both signed windows matched. The session preserved prior content on
failure, rejected a stopped reply and restored Back. Launcher and
Broker rejected mismatched callers before commit.

## Combined build at `7e63eac`

The [scene storage record](../../tests/composition/arm64-7e63eac.json)
identifies tree `3c4928a25a3191e23eeafdfaf111410d8417935b`. Its
SHA-256 with a trailing newline was
`263311918a17a536af189f5996ba8a88885f383578c4cd47a1fe31f23de68ed6`.
All five roles kept their direct imports, lock and tool versions
from `88ac377`. Only Raster contained the 3,482,967-byte
guest. The signed session matched both windows and refused both
incorrect callers. This report covers the ordinary composition,
separate from the [debug study](161-service-seal.md#diagnosing-a-failed-fixture).

## Combined build at `d4e4da3`

The [local CSS and short line record](../../tests/composition/arm64-d4e4da3.json)
identifies tree `1b55734dbaa90047f6dd2d42085ee85aa3814192`. Its SHA-256
with the trailing newline was
`2c0a4ee8326a5f837e60bb1f2d16bdc6d397cb1031199cba667dc5877fd6872b`.
All five roles retained the imports, tool versions and lock from
`7e63eac`. The 3,501,391-byte guest appeared only in Raster.
Both windows matched the reference. Both caller refusals, Stop,
style policy and Back passed. The offscreen M7 study is a separate
executable outside this package.

## Combined build at `d241d6a`

The [directory and layout record](../../tests/composition/arm64-d241d6a.json)
identifies tree `6c84ae75c929a6d2cda55252617f784f8e0ba479`. Its SHA-256
with the trailing newline was
`be226f4d2088d62794587e42d90584d6d987ca544c3f83cfd9df246f7eedf734`.
All five roles kept their direct imports, tool versions and lock from
`d4e4da3`. Only Raster contained the 3,524,457-byte guest. Two signed
windows matched 2,097,152 RGBA bytes, URL, title and one omitted image.
Both mismatched callers were rejected before commit. Stop, style
policy, failure retention and Back passed.

## Combined build at `03f947f`

The [reading list record](../../tests/composition/arm64-03f947f.json)
covers tree `183ad200391d50b7975b25a8848faafc20ba124e`. Its SHA-256
including LF was
`93d7c7ac931fe1270e0c5f63016126c603f48bc0c05a1bb8cc3e9d124ef2c92e`.
Direct imports for all five roles, tool versions and lock digest
matched `d241d6a`. Only Raster contained the 3,534,041-byte guest.
The signed windows matched 2,097,152 RGBA bytes, final URL, title and
one omitted image. Stop, policy restrictions, failure retention and
Back passed. Both services refused mismatched callers before commit.

## Combined build at `a875c5d`

The [responsive record](../../tests/composition/arm64-a875c5d.json)
covers tree `7a3dcedf05b49c9044364a87fbe554a5c711d594`. Its SHA-256
including LF was
`1176e8a233bc3f6dc2a3aa3ad75f095c7471c54d838e3eb77b9d04e34a61894a`.
Direct imports for all five roles, tool versions and lock digest
matched `03f947f`. Only Raster contained the 3,535,768-byte guest.
Two windows matched 2,097,152 RGBA bytes, URL, title and one omitted
image. Both caller refusals, Stop, style policy, failure retention and
Back passed. Width transitions are covered separately by the
[packet checks](../verification/renderer.md#responsive-packets).

## Combined build at `203aea0`

The [cascade record](../../tests/composition/arm64-203aea0.json)
covers tree `cf2a3e0c3d3ef7c82a16c5ace239488fbf1d2a11`. Its SHA-256
including LF was
`90242e566ff0f89eb96fb60aa0a9f9b758efb5c7fac91cbd456cf581e97e0062`.
All five direct import lists, tool versions and lock digest matched
`a875c5d`. Only Raster contained the 3,532,104-byte guest. Both signed
windows matched 2,097,152 RGBA bytes, URL, title and one omitted image.
Stop, style policy, failure retention, Back and both caller refusals
passed. The compiled QuickJS worker is tested separately.

## Visual and DOM build at `5586e47`

The [signed composition record](../../tests/composition/arm64-5586e47.json)
covers tree `8b46e5e4c55e6f1e3ed82c7832d8c3527c9017cb`.
Its SHA-256 including LF is
`c0c1d852a812ebff9f4aadca675a8109eed3e5933d42dcf5731858ee742579a2`.
All five lists of direct imports, tool versions and the lock digest
match `203aea0`. Only Raster contained the 3,627,250-byte guest.
Two signed windows matched 2,097,152 RGBA bytes, the final URL, title
and one omitted image. Both caller refusals passed. The signed session
retained failures, rejected a stopped reply, enforced style policy
and restored Back. The QuickJS fixtures run separately.

## Inline storage build at `34abf7c`

The [signed inventory](../../tests/composition/arm64-34abf7c.json)
covers tree `3b547c0e312d602b40028739bfac380807f82b7a`. Its SHA-256
including LF is
`88f60145b9b9f7336a1d34a83bf945ae9ffa73f6aeccaab57d86145dbb6edd49`.
Only Raster contained the 3,624,029-byte guest, 3,221 fewer bytes than
at `5586e47`. All five direct import lists, tool versions and the lock
digest matched. Both signed windows matched 2,097,152 RGBA bytes,
the final URL, title and one omitted image. The signed session retained
failures, rejected a stopped reply, enforced style policy and restored
Back. The broker and launcher each refused a mismatched caller.

## Reader and image build at `e2a357f`

The [signed inventory](../../tests/composition/arm64-e2a357f.json)
covers tree `dddd00a511c8d729b7aa423b8d68a41c0625cbef`.
Its SHA-256 including LF is
`f5910bd8b42d51a64afea91d127b816b3812dd536207456db3978e0f160142d9`.
Only Raster contained the 3,625,256-byte guest. The direct imports
of all five roles, versions and lock digest matched `34abf7c`.
Both windows matched 2,097,152 RGBA bytes, URL, title and one omitted
image. The signed session preserved failures, rejected a stopped
reply, enforced style policy and restored Back. Both caller checks
rejected the wrong process before commit.

## Media and bookmark build at `dda7541`

The [signed inventory](../../tests/composition/arm64-dda7541.json)
covers tree `4173554c0cc51acffa57c2e0307647d5a7052e0e`. Its SHA-256
including LF is
`a353176c72d96c32a136c78bd944dfa400eadeecd9f30630138da1f5618dc4e7`.
Only Raster contained the 3,652,493-byte guest. The five direct import
lists, tool versions and lock digest matched `e2a357f`. Both signed
windows matched 2,097,152 RGBA bytes, URL, title and one omitted image.
Both caller refusals, stopped reply rejection, style policy, failure
retention and Back passed. The separate native codec and VM queue
studies are absent from this application.

## Box, text and table build at `85d3ec7`

The [signed inventory](../../tests/composition/arm64-85d3ec7.json)
covers tree `0b6cf5eaab0391cbf61899fc7b1635718b8d810c`. Its SHA-256
including LF is
`3c982142df2d77911e8b57909ee661a40d316381e3d87c0b8b5847a70307fb05`.
Only Raster contained the 3,805,640-byte guest. The five direct import
lists, tool versions and lock digest matched `dda7541`. Both signed
windows matched 2,097,152 RGBA bytes, URL, title and one omitted image.
Both caller refusals, stopped reply rejection, style policy, failure
retention and Back passed. No new container name was created.

## Flex and Field Notes build at `de71d2f`

The [signed inventory](../../tests/composition/arm64-de71d2f.json)
covers tree `a85e46fc41ffba98ab629251f2afdcb3f87f21fb`. Its SHA-256
including LF is
`d9ea24c4f45e8b1b44fddb0cc796c1ba6d74d683bef038bbbb2f524acdc6845c`.
Only Raster contained the 3,850,837-byte guest. The five direct import
lists, tool versions and lock digest matched `85d3ec7`. Both signed
windows matched 2,097,152 RGBA bytes, URL, title and one omitted image.
Both caller refusals, stopped reply rejection, style policy, failure
retention and Back passed.

## Local file and verified worker build at `7bc3185`

The [signed inventory](../../tests/composition/arm64-7bc3185.json)
covers tree `69d3cfd29abb272a02b3aeee0e75b2b2feb4c056`. Its SHA-256
including LF is
`084babb69d2f83e991236cdf40929d2e364a0c3e572d31550d81198f437f28d9`.
Only Raster contained the 3,850,837-byte guest. The five direct import
lists and tool versions matched `de71d2f`. The lock
digest changed because the script package now names the already locked
libc as an optional dependency. No package was added.
Both signed
windows matched 2,097,152 RGBA bytes, URL, title and one omitted image.
Both caller refusals, stopped reply rejection, style policy, failure
retention and Back passed.

## Grid, content and local file build at `5cf08e3`

The [signed inventory](../../tests/composition/arm64-5cf08e3.json)
covers tree `64d2f355ea7490ce81d98156b226619af5126e40`. Its SHA-256
including LF is
`d126a8bc2b364d622742722cb4c4c48440562107b2ef188709e8f6a4c0c4ec57`.
Only Raster contained the 4,154,089-byte guest. The five direct import
lists, tool versions and lock digest matched `7bc3185`. Both signed
windows matched 2,097,152 RGBA bytes, URL, title and one omitted image.
Both caller refusals, stopped reply rejection, style policy, failure
retention and Back passed.

## Defaults and trial app build at `078bcfe`

The [signed inventory](../../tests/composition/arm64-078bcfe.json)
covers tree `e86fb27197e226875ab43396bb8d3f06d103a573`. Its SHA-256
including LF is
`267cd20fb5afd96321482463f2b8f7e7cf93e08296b96140efb6e38d9b8e0e42`.
Only Raster contained the 4,167,381-byte guest. The five direct import
lists, tool versions and lock digest matched `5cf08e3`. Both signed
windows matched 2,097,152 RGBA bytes, URL, title and one omitted image.
Both caller refusals, stopped reply rejection, style policy, failure
retention and Back passed.

## Galley build at `aea028b`

The [signed inventory](../../tests/composition/arm64-aea028b.json)
covers tree `a0115102e7ddca0faf8e095071b185cc762f70c3`. Its SHA-256
including LF is
`ee73372d46083e9843edbc9f816acde5397ac8badd206b929ba586f51eb7e043`.
Only Raster contained the 4,167,381-byte guest. The five direct import
lists, tool versions and lock digest matched `078bcfe`. Both signed
windows matched 2,097,152 RGBA bytes, URL, title and one omitted image.
Both caller refusals, stopped reply rejection, style policy, failure
retention and Back passed.

## Tree and sharp page build at `26aa1c0`

The [signed inventory](../../tests/composition/arm64-26aa1c0.json)
covers tree `79868ead79971e6029007af0a9a5a0b145096a8e`. Its SHA-256
including LF is
`5dfb7ac18cc525ade5dcc6a31a5b2308f11ff9747977a5d514ecad4f3ec815d9`.
Only Raster contained the 4,249,656-byte guest. The five direct import
lists, tool versions and lock digest matched `aea028b`. Both signed
windows matched 2,097,152 RGBA bytes, URL, title and one omitted image.
Both caller refusals, stopped reply rejection, style policy, failure
retention and Back passed.

## Lists and script engine at `cb429b9`

The [signed inventory](../../tests/composition/arm64-cb429b9.json)
covers tree `68e28934cedd415c5da8f8dc1579c9c02dce1893`. Its SHA-256
including LF is
`5089544c27aef661f357ba83e15fe67f07dd6951dfa59daf990767ca01f61896`.
Only Raster contained the 4,305,076-byte guest. The five direct import
lists and tool versions matched `26aa1c0`. The lock digest changed only for rquickjs, rquickjs-core and rquickjs-sys 0.15.0, which none of these roles links.
Both signed
windows matched 2,097,152 RGBA bytes, URL, title and one omitted image.
Both caller refusals, stopped reply rejection, style policy, failure
retention and Back passed.

## Joined margins at `5dad8ea`

The [signed inventory](../../tests/composition/arm64-5dad8ea.json)
covers tree `40da5cb8ac80364502c3f887d46d92556f197462`. Its SHA-256
including LF is
`d903df12be9938379b6cf54e0b0f026a3f303c2694a239cfe34278f1b73a3791`.
Only Raster contained the 4,311,139-byte guest. The five direct import
lists, tool versions and lock digest matched `cb429b9`. Both signed
windows matched 2,097,152 RGBA bytes, URL, title and one omitted image.
Both caller refusals, stopped reply rejection, style policy, failure
retention and Back passed.

## Boxes beside floats at `0d2e193`

The [signed inventory](../../tests/composition/arm64-0d2e193.json)
covers tree `736d19e34d9d669856fb80d3b2d426bbaf73d77b`. Its SHA-256
including LF is
`461d7031541ea140cc7dd2f252a714529e1ed78d5861cb0e33f85e64a35cbfee`.
Only Raster contained the 4,325,961-byte guest. The five direct import
lists, tool versions and lock digest matched `5dad8ea`. Both signed
windows matched 2,097,152 RGBA bytes, URL, title and one omitted image.
Both caller refusals, stopped reply rejection, style policy, failure
retention and Back passed.

## Table widths at `63c2e7a`

The [signed inventory](../../tests/composition/arm64-63c2e7a.json)
covers tree `1ae275ca546349106edd197aa51b536b4a5bb2ad`. Its SHA-256
including LF is
`72a2a7896922cc4121d49b44abe9eceb7884170b59cf58f94545a49ade93d13f`.
Only Raster contained the 4,336,514-byte guest. The five direct import
lists, tool versions and lock digest matched `0d2e193`. Both signed
windows matched 2,097,152 RGBA bytes, URL, title and one omitted image.
Both caller refusals, stopped reply rejection, style policy, failure
retention and Back passed.

## Page details at `fb55393`

The [signed inventory](../../tests/composition/arm64-fb55393.json)
covers tree `232e9aacad0ac5770ef86af86a2de946de6048c3`. Its SHA-256
including LF is
`f95e161701b81420c9ad72e75ea9b0025abb11ab8d55ea0d0311692fdccf30ee`.
Only Raster contained the 4,382,042-byte guest. The five direct import
lists, tool versions and lock digest matched `63c2e7a`. Both signed
windows matched 2,097,152 RGBA bytes, URL, title and one omitted image.
Both caller refusals, stopped reply rejection, style policy, failure
retention and Back passed.

## First-load answers at `e5d417a`

The [signed inventory](../../tests/composition/arm64-e5d417a.json)
covers tree `361f438baa28533f52ff3feb7ee6b320ed2a4df9`. Its SHA-256
including LF is
`f7402ae6a1871ba6af616b7175c1083b92f47dede5abe8e62401e8044db40138`.
Only Raster contained the 4,382,041-byte guest. The five direct import
lists, tool versions and lock digest matched `fb55393`. Both signed
windows matched 2,097,152 RGBA bytes, URL, title and one omitted image.
Both caller refusals, stopped reply rejection, style policy, failure
retention and Back passed.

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

[ADR 279](279-trial-inventory.md) extends the inventory to the signed sockets variant and distinguishes it from the final trial.
