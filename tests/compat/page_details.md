# Authored page details

One matrix fixes **60** original pages for
[ADR 257](../../docs/decisions/257-page-details.md). No case comes from WPT.

One observation passes when every distinct word, or its first part where it
breaks, starts at its listed place at 600 px: within 0.1 px across and 1.1 px
down. Chrome gave the places on 2026-12-26 with the same font families. It rounds
the ascent of each font, which explains the pixel. Names must be distinct. No
filters or skips. A mismatch or crash fails the run.

The cases cover [stretched boxes](../../crates/engine/tests/page_details/stretch.rs),
[breaks inside words](../../crates/engine/tests/page_details/words.rs),
[pictures on a line](../../crates/engine/tests/page_details/pictures.rs),
[text sizes](../../crates/engine/tests/page_details/type.rs) and
[groups and controls](../../crates/engine/tests/page_details/boxes.rs).
[Controls](../../crates/engine/tests/page_details/controls.rs) bound nested second
passes and check links, paint, borders and hostile sizes.
[Guest checks](../../crates/isolator/tests/page_details.rs) require byte equality
with native replies. Neither adds rows.
