# 139 · Apple Silicon release compiler inputs

**2026-12-22 · M4 · A03, F03, S04 · Offline evidence only**

[ADR 114](114-audit-evidence.md) predicted the Apple assembly selection
from ring's packaged build script. At `debf688` we checked that prediction
with the target compilers. Keep this
[replay](../../tests/audit-scope/apple.py) separate from both Linux and
the [signed composition](105-audit-scope.md#signed-build-and-closure).
No library, authority, trust policy or distribution change.

## Observation boundary

Start with the five offline trees, two entitlement inputs, 20 verified
archives and 1,642 unpacked files. Build only the broker library, the
wasm32-unknown-unknown guest and the embedded isolator library. Keep
one build job and incremental compilation off in a fresh private target.
Cargo executes local build scripts. Never run the guest or a broker.
The example's development dependencies, Swift, XPC and signing stay out.

Use macOS 27.2.1 arm64, deployment target 14.0, Command Line Tools SDK
27.2 (26B118), Apple Clang 21.0.0 (clang-2100.4.1.1) and the
aarch64-apple-darwin Rust 1.88.0 toolchain. rustc
`6b00bc3880198600130e1cf62b8f8a93494488cc` uses LLVM 20.1.5.
Cargo is `873a0649350c486caf67be772828a4f36bb4734c`.

Read Cargo verbose output and cc command reports in memory. Compare
[driver options](../../tests/audit-scope/apple_flags.py) and retain only
unit names, crate types and simple explicit cfg values. Check rustc
`-C opt-level=3`, `embed-bitcode=no` and `strip=debuginfo` on release
libraries and the guest. The six build scripts and three build dependencies
omit opt-level and specify `debug-assertions=off`. Ignore the values of
Cargo's hex metadata and filename suffixes after checking their shape.
Require the guest's 201,326,592-byte maximum linker argument and its path
in the isolator's rustc dependency record.

## Evidence

Use [the Apple record](../../tests/audit-scope/apple.txt) and
[reproduction steps](../verification/network.md#apple-release-replay).
Cargo reported 19 broker, four guest and 13 further isolator units.
The two library builds share the same target directory. The first
compilation of libc appears under broker. The 651 package paths from
rustc cover all 20 archives. They include 614 Rust sources, 34 DER
files, two cc detection sources and one README. Linux recorded 677
paths. All four Wasmi IR hashes match across the two platforms.
The compiler path rows use ADR 114's SHA-256 over distinct sorted
package-relative paths, including the version directory and one LF per
path. Wasmi IR rows separately bind each generated file reported by rustc.

The 24 ring compilations include 12 library C units, the separate
`constant_time_test.c` and 11 pregenerated `ios64` assembly files. Require
a one-to-one match among the Clang invocation, source, dependency rule
and arm64 Mach-O object. Each object row names the translation unit and
hashes the complete object. Two separate units, `gfp_p256.c` and
`p256.c`, produce identical object bytes. Preserve both associations.
The 47 distinct package paths include the
24 sources, 21 headers and two inline files. Each dependency rule must
also name the selected SDK's `SDKSettings.json` first. This is the sole
non-package entry allowed. It is excluded from the package digest.

Check Clang's complete argument list for these objects, including
`-O3`, `-DNDEBUG`, `-gfull`, the target and minimum version, both
include directories and `-MMD`. The latter omits system headers.
Map the private Cargo and build roots to `/cargo` and `/target` for
debug information. Map guest source paths to `/workspace` because panic
locations otherwise retain checkout names. Reject residual private
prefixes before hashing. This costs a separate clean build and yields
identities for this instrumented recipe only.

## Combined renderer replay

The original record at `6dbcae3` used the renderer from `debf688`,
SHA-256 `609cad6060e5f5c58263d40a6a924a61a6e6405422cdd117a215de1fb1970aa4` after path remapping.
At `fb22b50` two fresh Apple builds with the new box and paint code
agreed on SHA-256 `beaca278864843bc7df4f93971c2c04db46dbd2b7ef037ec591e98443ce385ad` for that row. The other 66 rows,
including all 24 native objects and four generated IR hashes, matched
the earlier report exactly. The record at that revision
had SHA-256 `d6a84d27a15ae8a1e7b92f7beedc57561bb510ff0d04d174356a9ab3d52bf489`.

At `15882cb` two new clean builds with wrapping, list items and calculated
colors agreed on the new remapped guest SHA-256
`90f80802362b5ce5b1a8b25d10594a32ea205f75a023768819994d86af5c434b`.
All 66 other rows matched, including the 24 ring object rows. The
[record](../../tests/audit-scope/apple.txt) has SHA-256
`1f152761206fe222d557d3e170e36f8565d0b8d2fd8086c7d907d889a615504a`.
After pinning it in the [dependency comparison](144-audit-review.md),
the full Linux path report remained byte-identical.

At `0fd6c6e` the combined CSS and viewport changes produced guest
`4a4a45c27138196df88a2b749c1636ac0c56b67a0a22f9d17b9b8c9f9622978c`
in two new clean builds. All 66 other rows matched. The record's new
SHA-256 is `593348d3dfa91b0d40f10c70f63e2d86f1592de002616bdb3660a58bf3f4a451`.
Replaying the comparison with that pin reproduced the same path report.

At `4373216` two clean runs agreed on the new guest
`dfa25f7be294ea4095792e24f8b062c04f2a9d61552d8d27511af637ad8977a0`
after the line and display changes. All 66 other rows matched, including
the native objects. The complete record now has SHA-256
`417233e845b402bd9005eafcba5deb84d1efaff5e037c98cf253ed99fd6fd473`.

Two fresh builds at `cb13957` matched on every row. The remapped
guest changed to `481c23da63df24c92a1b7e4e73f3dc61d49d77558df4e50253484528ce052fb5`.
All 66 other rows matched the earlier record. The full report now has
SHA-256 `9fcba40ab9be10f6b1387ba47f31a6708cc70bf9b25ff3d0fb93af24dee2abd0`.

Both clean builds at `61ae755` changed only the remapped guest
to `7f01931ebe3894aee03451cae6236744e59fd73b01ff3e96a3c6208f255687a5`.
All 66 remaining rows matched `cb13957`. The full record now has
SHA-256 `6bb2bdc747aa039ecedd9c3cf1cedfed8b45e63ab581fa6a4980a2c2d9574f2b`.

At `19b5be5` two clean builds agreed on the remapped guest
`d7b7f43201b96b121f4cf34c3df86ae40aa750d224f55627739199bc5f2578a9`.
Only that row changed from `61ae755`. The full record has SHA-256
`08e480659641cdc6389d10611bdaa4c5917d379c8290294b88974292fa55d915`.

Two fresh builds at `88ac377` agreed on the remapped guest
`7f19ce5bcea491cf08763a258cfe78d87974864ee1b32ab5cd4ad39ab98334d3`.
All 66 other rows matched `4acc212`. The full record has SHA-256
`7e4a27ad8c2b10b0b862db4cd67310c286368e4adfc6eca087385d871f57c5ad`.

Two fresh builds at `7e63eac` agreed on the remapped guest
`ca63d293aa51fba0699f67c39db2dbe99b5345826a3bde6623ef9312e5fb960f`.
All 66 other rows matched `475d31b`. The full record has SHA-256
`caadc02f046ed3b372eea07d16ecd767aa1f145318f7849eb9e2b9603283c605`.

Two fresh builds at `d4e4da3` agreed on the remapped guest
`ececb69f71654c12907bdf86a8d8f16e3cab855e45a5f160c21ae8770a4d0c35`.
All 66 other rows matched `070da2c`. The full record has SHA-256
`7fe0d93abb9704d4daccd8464120a65af92496bca90f72003c141b9db839b77a`.

Two fresh builds at `d241d6a` agreed on the remapped guest
`6b1e9ab8aa624c8a66263c474888131f95015c28795a8d70e9643c5e00f3eef9`.
All 66 other rows matched `df839db`. The full record has SHA-256
`3269080c4926ebff07899a80ffd3ce2212b0886fd9f2503dc277b180e7025caf`.

Two fresh builds at `03f947f` agreed on the remapped guest
`bb763d428ecfec945bcf2072a3ec336b6628d74ea86447e19a91ccfcdeb4997c`.
All 66 other rows matched `d52b878`. The full record has SHA-256
`86b759a84b71fef754511f5f675ae335812bea71d38a4d94f0df67b62d7e102a`.

Two fresh builds at `a875c5d` agreed on the remapped guest
`96ef0a1f7d68a67b042ea44058bc8e64f1863f10da231c5f2764056c1897ef1d`.
All 66 other rows matched `4931bb7`. The full record has SHA-256
`7df0fdbabe5580e8b458ab0ed21be5cfc04fc7515e86f87932346c7d94217d83`.

Two fresh builds at `203aea0` agreed on the remapped guest
`5111583681daf0392c5c278101a13105f670651bad9a1ec176de4a64688dc354`.
All 66 other rows matched `51a8ca1`. The full record has SHA-256
`1b50fdb14a58829953e723cdbfc00afcc656d24f007f6ba050646e1ebf31bcce`.

Two fresh builds at `5586e47` agreed on the remapped guest
`af46aa5c056488d2d5c92c8fb10b602f1415f5dafb4221646259cfd444580537`.
All 66 other rows matched `87b1f41`. The full record has SHA-256
`d7e8b856e87b3770b521d7334b307f7866377bb36f8ec43e5ed83d727de3964b`.

Two fresh builds at `34abf7c` agreed on the remapped guest
`8b7b82e85128a221644756e1d938d60e6ae53edd386dbab8c63e4b19d4ded634`.
All 66 other rows matched `666529f`. The full record has SHA-256
`7f51c9f74cfcdf906e61194dabb8b92c3f314455ecbacdd2b529740ca65fb6b0`.

Two fresh builds at `e2a357f` agreed on the remapped guest
`3b6d356f153621a221c8a95ab3aa8a2435a31f9df5063f30c1ecf1a9de28394f`.
All 66 other rows matched `53b4cf6`. The full record has SHA-256
`71552632518cdfa764cf2f8221996618b9020b146c5eeacd7b3a8d6b1365b714`.

Two fresh builds at `dda7541` agreed on the remapped guest
`cc9710fe1025f13398fa0f256c5be9d5d6a4ce8e61319a88cf5dfca2090e2f54`.
All 66 other rows matched `784d6a5`. The full record has SHA-256
`d454bd74ce9bc58fb6e01867f2cb1fea7af3c5dc7c1295dae8c2e129a7fb86f0`.

Two fresh builds at `85d3ec7` agreed on the remapped guest
`b1cc6fee9dd468796cf70ae6cba5ffd7efca9ca571eb98e12f4a678078ac19e0`.
All 66 other rows matched `dda7541`. The full record has SHA-256
`f4b9053297814272123ca871514a92c093e8e677af9ec5447fe26566ea79e082`.

Two fresh builds at `de71d2f` agreed on the remapped guest
`5bda8814abd8ccf58a2ed2bebb3d612adb095c44d4969c96c029632f8eecad14`.
All 66 other rows matched `85d3ec7`. The full record has SHA-256
`4d346569e2a7393f4b588d0dfe308c14ccf0017ae9c6575e81440b77549cf538`.

Two fresh builds at `7bc3185` agreed on the remapped guest
`5bda8814abd8ccf58a2ed2bebb3d612adb095c44d4969c96c029632f8eecad14`.
All 66 other rows matched `de71d2f`. The full record has SHA-256
`4d346569e2a7393f4b588d0dfe308c14ccf0017ae9c6575e81440b77549cf538`.

Two fresh builds at `5cf08e3` agreed on the remapped guest
`0c3c6eb8b1f70e50d9351394b510e48b67cd9c2defd5e9e458ae6f084a1f82d9`.
All 66 other rows matched `7bc3185`. The full record has SHA-256
`c99633e78270fb16b97af7d4008a59769aafd6641cd2d11d941733bdfadfac4a`.

Two fresh builds at `078bcfe` agreed on the remapped guest
`4596e1cec4acc830209f4ad533b7fa452ee1dd74b2f7796d6e6b0f7829646f58`.
All 66 other rows matched `5cf08e3`. The full record has SHA-256
`80cfd02200bd483af4e1f37536491ac1e68ce857a02f66086b3f8c422d37c360`.

Two fresh builds at `aea028b` agreed on the remapped guest
`2eb2dc77bd64b283751c19678c93e0eefdef49e64013bf6e2751cd69b18d3c87`.
All 66 other rows matched `078bcfe`. The full record has SHA-256
`ddb2b81d1ef95b24420f7daf1db446faad2b0d2d505f43851ba87543a02d503c`.

Two fresh builds at `26aa1c0` agreed on the remapped guest
`81ff8d5f665e56f1fa85b8f0dd51ad0241db829a51a8c9265e21b6dd4334b788`.
All 66 other rows matched `aea028b`. The full record has SHA-256
`dbdc4af9c9f41c67e1be8687fc10c6570616c167780508dac47be1e2662e758d`.

Two fresh builds at `cb429b9` agreed on the remapped guest
`7abebee0e15cc27b2d6f1b3daac57e26e1b713597eeffb97d15b3a4125785dcc`.
All 66 other rows matched `26aa1c0`. The full record has SHA-256
`f2652c53aad04a2bf9d6b5a3c68b155f55a6d1d98e3d5004c13333caa3f8f587`.

Two fresh builds at `5dad8ea` agreed on the remapped guest
`8e0e22efa98e91fe49090d193ff86eb2878a5850a46f72cd4bae7463648e2568`.
All 66 other rows matched `cb429b9`. The full record has SHA-256
`134676355ec3e4625fdd634a9ffdd1467d44bfb689af827325d34b726e2c69fc`.

Two fresh builds at `0d2e193` agreed on the remapped guest
`25d7363c9a31b6411af843be010b86c1bd1d662c3575940d4ea47eb70dccc22e`.
All 66 other rows matched `5dad8ea`. The full record has SHA-256
`fbb33664be6819609c64d438816976149c15ca25c8e99ea3bd4a416c123f5177`.

Two fresh builds at `63c2e7a` agreed on the remapped guest
`223d796756c2a6df9dc616600f8faa9ada5da8fd83d91ad19d44a83e696872ec`.
All 66 other rows matched `0d2e193`. The full record has SHA-256
`859c4c095c4d1739b900624c69980899d0b8aabd57f71634170dd6e856103170`.

Two fresh builds at `fb55393` agreed on the remapped guest
`57e636f87d04fd0876d45b50087708272cce36dbf0c3b6061a9c6807735ecdba`.
All 66 other rows matched `63c2e7a`. The full record has SHA-256
`64143b83c7dd8068b86f9a6da0863f4d70e720b7d2845144568ae79f1798e210`.

Two fresh builds at `e5d417a` agreed on the remapped guest
`57e636f87d04fd0876d45b50087708272cce36dbf0c3b6061a9c6807735ecdba`.
All 66 other rows matched `fb55393`. The full record has SHA-256
`64143b83c7dd8068b86f9a6da0863f4d70e720b7d2845144568ae79f1798e210`.

This guest uses remapped compiler paths. The separately
[signed package](140-signed-evidence.md) uses the ordinary build recipe.
Compare the inputs of each recipe separately. Neither digest authenticates
the other binary.

## Limits

Assume trusted tools, SDK, local checkout, Cargo configuration and
quiescent cache. Driver arguments and dependency files omit implicit
compiler settings, system headers, tool binaries, arbitrary build script
reads and the Rust sysroot. Path sets omit multiplicity and workspace
sources. Compiled objects alone cannot show archive membership, final
link retention or execution. No executable or signed slice comparison.

The [historical reports](105-audit-scope.md#original-reports) still do
not cover these precise versions and integrations. Repeat on a supported
toolchain. Complete the [personal self-audit](149-personal-audit.md) through the final binaries, verify
launch binding and repeat target isolation and resource checks before
reconsidering [M4](../gates.md#before-adding-network-privilege).
Public access, scripts and distribution remain blocked.
