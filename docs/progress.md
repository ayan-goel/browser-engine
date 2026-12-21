# Project progress

**Current stage** · M0 documentation baseline. No browser implementation exists.

Read [the milestone gates](../SPEC.md#milestones) for acceptance criteria and
[the decision index](decisions/README.md) for rationale. Newest entries come first.

## M0 design baseline

**2026-12-21 · Spec revision 0.1 · Documentation only**

### Changes

- Established [SPEC.md](../SPEC.md) as the current contract, with separate gates
  for an offline reader, everyday WebKit browsing, styled documents, isolated
  network access, scripting and broader compatibility.
- Added the [README](../README.md), [contribution rules](../AGENTS.md),
  [documentation workflow](README.md) and [acceptance cases](verification.md).
- Initialized the repository on main and created a private GitHub repository
  named after the workspace. Private visibility preserves the option to publish
  publicly later without disclosing the initial design by default.

### Choices

The proposed [platform](decisions/001-scope.md) and [engine selection](decisions/002-engine-selection.md)
keep the custom engine independently testable while targeting everyday use early.
[CPU rendering](decisions/003-rendering.md), [staged isolation](decisions/004-isolation.md)
and [separate data stores](decisions/005-storage.md) define the initial technical
boundaries. [Maintenance rules](decisions/006-maintenance.md) keep the current
contract and historical evidence synchronized. Library versions, file-size limits
and resource ceilings have no runtime validation yet.

### Evidence

The staged diff contained only 13 Markdown files. Local links and anchors,
heading levels, table column counts, the decision index and the mapping of all
26 acceptance cases to milestones passed structural checks. The staged whitespace
check passed. These checks cover the documentation only. M1–M6 are unstarted.
No build, runtime test, benchmark, website compatibility check or security review
has run.

### Next

Await owner direction before starting implementation. The first proposed outcome
is the offline reader in M1. The [open questions](../SPEC.md#open-questions)
identify which choices need resolution before each stage.
