# Project documentation

Start with [SPEC.md](../SPEC.md). It defines what the browser must do and when
a capability can be enabled. Use this directory to understand how the design
evolved and what has been demonstrated.

| Question | Where the answer lives |
| --- | --- |
| What is the current contract? | [Specification](../SPEC.md) |
| Where is each feature implemented? | [Implementation map](implementation.md) |
| What did the browser window look like before, and why? | [Field Notes in the app](decisions/234-field-notes-app.md), from [two layouts](decisions/191-reader-chrome.md) and [offscreen captures](verification/shell.md#reader-chrome-study) |
| What replaces that look? | [Galley](decisions/246-galley.md) and its [captures](decisions/246-galley.md#captures), chosen from [three directions](design/directions/README.md) |
| What happened, and what remains? | [Progress log](progress.md) |
| What blocks public loading at `f7572a4`? | [M4 network readiness review](network-readiness.md) |
| Can the pinned roots support a first public read? | [Broker trust and dependency review](decisions/054-broker-trust.md) |
| Which roots does the offline broker exclude? | [Reviewed Mozilla subset](decisions/056-trust-filter.md) |
| What did the independent public-record check establish? | [Pre-trial review and remaining blockers](decisions/102-trial-review.md) |
| Which missing issuer certificates were recovered? | [Eight archive matches](decisions/126-issuer-review.md) and [DHL's superseded CA](decisions/127-issuer-seven.md) |
| What must the personal self-audit cover? | [Acceptance criteria](gates.md#personal-self-audit) and [current findings](self-audit.md) |
| Which library versions and signed builds do the audits cover? | [Candidate scope and gaps](decisions/105-audit-scope.md) |
| Which certificate checks can run offline? | [Path exclusions and CT policy](decisions/103-certificate-status.md), [synthetic issuer status](decisions/112-issuer-status.md) and [revocation evidence for fixed paths](decisions/143-status-bundle.md) |
| How do HTTP policy and resource limits reach the page? | [Document and response self-audit](decisions/153-audit-pipeline.md) |
| What did the dependency self-audit cover? | [Downstream assessments and source differences](decisions/144-audit-review.md) |
| How is the Apple CT list's age decided? | [Our own verified fetch](decisions/238-ct-freshness.md), [the source search](decisions/237-ct-statement.md) and [snapshot checks](decisions/170-ct-window.md) |
| How may public security evidence be refreshed? | [Manual trial limits](decisions/160-trial-maintenance.md) |
| Can a Mac harness verify the pinned SCTs and CRL dates? | [Offline signature checks](decisions/150-mac-crypto.md) |
| Which supplied CRLs can the manual tool check? | [Offline CRL staging](decisions/159-issuer-check.md) |
| What can macOS report about a historical path? | [Offline Apple trust study](decisions/148-offline-trust.md) |
| Can a verified path and name authorize a public GET? | [Public certificate admission](decisions/135-status-veto.md) |
| What do the offline CT tests establish? | [Embedded counts](decisions/113-ct-model.md) and [historical signature verification](decisions/121-ct-reference.md) |
| Can the browser verify a certificate timestamp itself? | [Offline SCT verifier](decisions/239-sct-verifier.md) |
| How would one day's evidence reach the broker? | [Compiled bundle for one page](decisions/240-trial-evidence.md) |
| Which issuer and page types may the trial use? | [M04 in place of M03](decisions/241-issuer-m04.md) |
| How would the address bar reach a web page? | [Separate trial app](decisions/244-live-path-app.md), offline, with a locked network recipe |
| Why are web pages sharp, and what would text selection need? | [Density, background and missing text](decisions/249-crisp-pages.md) |
| What follows the completed trial? | [Reusable HTTPS](decisions/311-reusable-https.md) and the [historical runbook](trial-day.md) |
| What is left before one live page? | [First load list](first-load.md) |
| Do the unpacked sources match the archives? | [Package and compiler evidence](decisions/114-audit-evidence.md) |
| Which ring sources produced which Apple Silicon objects? | [Release compiler evidence](decisions/139-apple-inputs.md) |
| What does guest storage denial establish for M4? | [Internal readiness review](m4-readiness.md) |
| Can a disposable worker run one supplied page? | [Offline document study](decisions/228-offline-document.md) |
| What may a local file I pick do? | [Grant, threats and limits](decisions/235-local-file.md) |
| Which M2–M5 checks are still open? | [Single-engine gate checklist](gates.md) |
| Can one parent check and forcibly stop its own suspended child? | [Dynamic signing checks and the limits of suspension](decisions/133-owned-launch.md) |
| Can a worker keep a checked image without a second executable lookup? | [Single-use owner and the limits of fork](decisions/141-atomic-owner.md) |
| Which identity does an XPC service launch constraint check? | [Responsible app and parent constraints](decisions/161-service-seal.md) |
| Can a managed service satisfy both worker contracts? | [Apple service and extension lifecycle review](decisions/184-service-contract.md) |
| Can the service run a fixed raster without a nested tool? | [Embedded interpreter and lifetime limits](decisions/169-xpc-raster.md) |
| How are workers checked, stopped and accounted for? | [Accepted worker contract](decisions/236-worker-contract.md) and [its real-program study](verification.md#verified-launch-study) |
| What can a parent withhold after its child starts? | [Cooperative page release and its limits](decisions/142-release-handshake.md) |
| Which isolation checks ran on the two-service build? | [Five-role evidence matrix](decisions/109-isolation-matrix.md) and [instrumented composition](decisions/129-composition-access.md) |
| Which M2 shell and profile results apply to the app? | [Shell evidence and storage audit](m2-readiness.md) |
| Why was this design chosen? | [Decision index](decisions/README.md) |
| How do we reproduce a result? | [Verification guide](verification.md) |
| What must a contributor do? | [Agent and contributor rules](../AGENTS.md) |

## Change workflow

1. Read the current requirement and related decisions. Identify any conflict
   between the requested change, existing behavior and the specification.
2. Revise the relevant contract in SPEC.md before changing behavior. Preserve
   requirement IDs so past evidence remains traceable. Mark retired IDs explicitly.
3. Record each choice, its alternatives, why it was made and its cost. Small local
   choices belong in the progress entry. Give durable decisions a numbered record.
4. Make only the authorized changes. Keep examples, commands and diagrams aligned.
5. Check the result. Add a dated progress entry and update the spec revision record
   with a link to the evidence. If behavior is unchanged, state that and describe
   what was verified. Update the README when the first-run experience changes.
6. Review the entire change together. Missing evidence stays labeled unverified.
   Verify each milestone independently.

## Progress entry template

Use a unique heading suitable for a stable GitHub anchor. Put the newest entry first.

> ### YYYY-MM-DD Short description
> **State** — Planned, in progress, blocked, verified or reverted.
>
> **Scope** — Milestone, requirement IDs and spec revision.
>
> **Change** — Observable result and affected components.
>
> **Choices** — Rationale, alternatives, tradeoffs and decision links.
>
> **Evidence** — Checks, inputs, results and limitations.
>
> **Next** — Remaining work, blockers or the next authorized action.

When a log becomes difficult to scan, move older entries into dated files under
`docs/progress/`. Keep a summary and links in the main log and repair incoming
anchors in the same change. Preserve historical failures and corrections.

## Resolving disagreements

The current spec governs intended behavior. A failing check exposes a gap. It
does not silently redefine the requirement. If the design itself must change,
revise the spec and document the decision. If owner direction is needed, record
the unresolved question and keep the last agreed boundary.
