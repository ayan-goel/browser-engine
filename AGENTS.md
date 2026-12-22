# Working in Browser Engine

Read [SPEC.md](SPEC.md), [the documentation guide](docs/README.md),
[recent progress](docs/progress.md) and the relevant [decisions](docs/decisions/README.md)
before changing this repository. These rules apply throughout the tree.

## Current boundary

The owner authorized implementation on 2026-12-21. Build and verify one slice
at a time. Record the actual results before advancing. Preserve the public
network, scripting, privacy and distribution gates in SPEC.md. A roadmap
item alone never authorizes weakening a gate or publishing a release.

## Design

Make the window, tabs, address bar, menus, settings, new-tab page and error
pages distinctive, beautiful and polished. Avoid generic AI-default UI.
Before any UI work, read and apply `frontend-ui-engineering`. Study real
reference browsers and design systems. Read and apply `blob:designs` to mock
multiple options before building. Review screenshots of the implemented states
against the chosen mockups and fix discrepancies. Record the references,
choice and evidence under [D01](SPEC.md#design). The full redesign belongs to M7.

## Keep the specification and documentation current

1. Identify the requested outcome, the affected requirement IDs and the current
   milestone. Check existing work and preserve unrelated changes.
2. Update **SPEC.md first** when behavior, design, constraints, scope, interfaces,
   dependencies, milestones or acceptance criteria change. Keep one current
   description of each requirement. Flag conflicts instead of guessing.
3. **Every change set must touch both SPEC.md and docs/progress.md**, including
   fixes, refactors, experiments, tests and documentation work. If the contract
   is unchanged, update the current evidence or revision entry in SPEC.md with
   what changed and link to the log. Never churn wording just to change a date.
4. Record **every design choice and change of direction** in `docs/`. For local
   choices, include the reason, alternative and tradeoff in the progress entry.
   For durable decisions, add a numbered [decision record](docs/decisions/README.md)
   and update its index. Preserve earlier reasoning and link replacements both ways.
5. Update every affected guide, example, status, command and README link in the
   same change. Never leave documentation for a later PR. Log partial work,
   failed attempts that affect the plan, blockers and next steps honestly.
6. Verify the diff and the relevant acceptance cases. Record checks, outcomes,
   limitations and unrun checks. Before committing, confirm the spec, docs and
   actual tree agree. Reference the requirement IDs in the change description.

Group related edits into a coherent change set. One synchronized entry covers
that set, including its documentation updates. Record progress before handing
off unfinished work.

## Write small, readable modules

- Give each file one clear reason to change. Separate UI, policy, I/O, parsing,
  layout and rendering. Prefer explicit data flow and small, testable functions.
- Aim for **under 200 lines per handwritten source or test file**. At 250 lines,
  split by responsibility before growing further. Keep handwritten files at or
  below **300 lines**, including comments and blank lines. Extract cohesive
  submodules or test suites early. Never compress formatting to meet the limit.
- Generated files, lockfiles and raw fixtures are outside the source limit.
  Keep supporting docs focused and give long specifications a linked index.
- Use descriptive domain names, minimal public surfaces, typed errors and
  explicit ownership. Avoid catch-all utilities, speculative abstractions,
  hidden global state and duplicated policy checks.
- Follow the language formatter. Use Rust's standard naming conventions. Keep
  platform bindings at the edge. Confine any necessary unsafe operation to a
  reviewed boundary with a precise safety argument and tests.

## Comment with purpose

- Explain **why** a decision matters, which invariant must hold and what breaks
  if it changes. Prefer one to three short, professional sentences close to the
  relevant logic. Use full sentences consistently.
- Always explain non-obvious lifecycle transitions, resource limits, trust
  boundaries, persistence of sensitive data, deterministic test controls and
  metric comparisons. State the failure behavior. Use `INVARIANT:` for critical
  rules and `SAFETY:` for unsafe Rust preconditions.
- For performance work explain the workload, mechanism, assumptions and cost.
  For comparisons explain the statistic, threshold and noise controls. Distinguish
  a predicted effect from a measured result.
- Avoid narration, obvious syntax, trivial getters, redundant README text,
  commented-out code, speculative claims and unsolicited TODOs. Never pad a file
  with comments. Review each comment after changing the logic.
- For an LLM-generated proposal, lead the proposed diff with a short summary
  comment covering change, impact, safety assumptions and actual verification.
  Keep proposal metadata out of permanent file headers.

## Verification and scope

- Use the [verification guide](docs/verification.md). Test observable behavior,
  cancellation and failures. Add a regression case for each bug fix.
- Never disguise a failing test with a skip, weaker assertion or unexplained
  snapshot update. Never claim an unrun check passed.
- Do not weaken security gates, replay submissions, share engine credentials,
  or use personal browsing data in fixtures, logs or commits.
- Keep each task scoped. Obtain owner direction before expanding platform scope,
  changing privacy defaults, adding a privileged capability or publishing a release.
  Commit or push only when the user has authorized it.
