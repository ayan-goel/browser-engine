# Design decisions

These records explain the [current specification](../../SPEC.md). Records 001–006 describe the initial direction. Records 007 and 008 identify
which technical choices the first builds actually use. A working implementation
does not establish that its full milestone has passed.

| Record | State | Scope |
| --- | --- | --- |
| [001 · Scope and platform](001-scope.md) | Proposed | Rust engine and macOS host |
| [002 · Engine selection](002-engine-selection.md) | Proposed | Default engine, fallback and navigation |
| [003 · Rendering strategy](003-rendering.md) | Proposed | Offline fixtures, CPU rendering and invalidation |
| [004 · Isolation](004-isolation.md) | Proposed | Process boundaries and staged access |
| [005 · Storage](005-storage.md) | Proposed | Profiles, history, recovery and private windows |
| [006 · Project maintenance](006-maintenance.md) | Accepted workflow, proposed size limits | Documentation, module size and comments |
| [007 · Native reader](007-reader.md) | Adopted for M1 | Swift host, Rust ownership and rendering |
| [008 · WebKit app](008-webkit-host.md) | Adopted for M2 | Sandbox, session ownership and testing |

## Recording a choice

Use the next number and a short filename, such as `009-text-shaping.md`.
Include date, state, relevant requirements, context, decision, alternatives,
consequences and the evidence that would justify revisiting it. Update this
index, [progress](../progress.md) and the [specification](../../SPEC.md) together.

A proposed decision describes the current design direction. Mark it accepted
when confirmed and record the basis. To change a decision, create a successor,
link back to its predecessor and mark the earlier record superseded with a link
forward. Leave the original reasoning intact. Mark rejected proposals explicitly.
Keep historical records out of the current contract.
