# 251 · Stay on Rust 1.88.0

**Lead decision · 2026-12-26 · M4 · S01–S04, V01–V04**

Answers item 22 of the [first load list](../first-load.md). Ayan allowed a Rust
update inside the project (Q8). Rust supports only its newest release, so
1.88.0 gets no fixes. The question is whether a newer one is safer for us.

## What a newer release would fix

The project's [advisories](https://github.com/rust-lang/rust/security/advisories) and
[release notes](https://github.com/rust-lang/rust/blob/master/RELEASES.md) since
June 2025, read on 2026-12-26, list these:

| Advisory | Affects | Us |
| --- | --- | --- |
| CVE-2025-11233 | Path separators on Cygwin | Not built there |
| CVE-2026-33055, CVE-2026-33056, CVE-2026-5223 | Unpacking crates from other registries | crates.io only, with locked digests |
| CVE-2026-5222 | Credentials for other registries | None used |
| CVE-2025-15661, CVE-2026-55199, CVE-2026-55200 | Cargo's SSH library | Builds are offline and fetch over HTTPS |
| CVE-2026-6042, CVE-2026-40200 | The musl C library | Not linked |

## What a newer release would bring

Releases 1.96.1, 1.97.1, 1.98.1 and 1.99.1 each corrected a compiler that
silently built safe code wrongly. Three more such reports are open against
the current releases: [#164295](https://github.com/rust-lang/rust/issues/164295) and
[#165528](https://github.com/rust-lang/rust/issues/165528) since LLVM 23, and
[#166733](https://github.com/rust-lang/rust/issues/166733) since LLVM 22.
This browser relies on safe Rust to parse hostile pages, so a
wrong bounds check there is worse than any advisory above.

A trial of 1.100.1 and 1.101.0 on 2026-12-25 reproduced open cases on Linux
and Apple Silicon. On 2026-12-26 the examples from #164295 and
[#158206](https://github.com/rust-lang/rust/issues/158206) gave right answers on
1.88.0 at levels 2, 3 and s. The first still failed on 1.100.1 at levels 2 and 3.

## Decision

Keep 1.88.0 for the first live load and until a release has none of these open.
Look again before the trial day and whenever an advisory touches the
standard library on macOS, Cargo with crates.io or WebAssembly output.

- **Move to 1.100.1 or 1.101.0.** Supported, but known to build safe code
  wrongly. Turning off one compiler pass avoids one report and changes our guest.
- **Move to a release in between.** Those get no fixes either, and most
  carry one of the errors above.

The cost is an unsupported compiler. A future fix would reach us only by
moving. The trial's pinning scripts stay on the branch `feature/rust-update`.
macOS updates remain Ayan's choice.
