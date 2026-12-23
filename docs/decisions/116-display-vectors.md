# 116 · Offline WPT display

**Partial M6 evidence · 2026-12-22 · X1, V01–V02, R05–R06**

## Selection

Use all top-level test calls in the [three display files](../../tests/wpt/README.md#display-selection)
at the [existing pin](027-offline-wpt.md). Limiting the sample to the
three supported keywords would hide alias, compound and layout gaps.
Count the validity and computed calls separately because each represents
a different upstream assertion. The two files repeat 108 inputs. Require
the same input and canonical reference at each pair of reviewed positions.
The hashes protect the original bytes, including the 55 invalid calls.

The four position and float calls each set up one scripted test with
several assertions. Record four skips. Treating their nested assignments
as independent literal calls would lose the state that changes display.
Keep the upstream script inert and reject unexpected call forms.

## Observation

Check the [declaration count](../../crates/engine/src/css/display_tests.rs)
before the cascade. For each literal call the [style test](../../crates/engine/tests/wpt/display.rs)
parses two fresh documents. A rejected declaration must preserve both
prior values in turn. For example, the reference for `flow` is `block`,
the default for a div. Observing that default alone would credit a
rejected declaration. Require a following width to survive as well.

Keep a known failure only for a reviewed positive call with zero parsed
declarations and both fallback values intact. Review any other result,
including improvements. Once a new display type is represented, extend
the test's exhaustive keyword mapping before changing expectations.

This checks the engine's declaration and computed style interfaces.
The valid calls use the canonical spelling as a local style control.
No CSSOM serialization, layout of these display types, script or public
loading is exercised. The fixture renderer and all gates stay unchanged.

## All literal display calls

After [flex](176-flex-flow.md), [implicit grid](177-grid-flow.md) and
[table wrappers](178-table-roles.md), no display call needs a known
failure exception. Check each of the 216 positive references directly
against its pinned source line. Keep the 55 invalid rejections, following
width, two prior values and four whole scripted skips. Removing the
exception branch makes any future literal mismatch a failure.

## Later extension

[ADR 182](182-position-flow.md) replaces the two position skips with
direct Rust equivalents of the complete assertion groups. The original
call count and source hashes remain unchanged.

## Horizontal floats

[ADR 183](183-float-flow.md) supersedes the two whole float skips for the bounded horizontal fixture subset.

## Shared assertion sequence

The [four callers](../../crates/engine/tests/wpt/affected.rs) vary only
in property and value. Keep one ordered sequence of 17 assignments,
then remove the triggering property and display on the same parsed
target. Compare the entire initial and restored computed style.
A changed group or unreviewed trigger must fail. The translation does
not execute upstream JavaScript. Keep each group as one observation.
