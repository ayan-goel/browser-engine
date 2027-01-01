# 272 · Public script approval and inline response policy

**Owner approved, activation blocked · 2026-12-26 · M4, M5 · F01–F04, J01–J03, S01–S04, V01–V04**

The owner approved running JavaScript on public sites. This changes the
script exclusion in [ADR 036](036-broker-authority.md) only. The broker
retains the sole outbound grant, covering deliberate HTTPS documents and
same-origin CSS and images. No script fetch, network binding, file grant,
profile access, login, form submission or new storage. The first trial
remains static. Public loading requires separate final approval of the
exact page and build.

## Response headers

Begin with classic inline elements already present in a document.
The broker evaluates [CSP inline checks](https://www.w3.org/TR/CSP3/#should-block-inline)
on supplied responses using the existing public policy path. Only final
accepted HTML installs the result. A canceled or replaced generation is
stale. Redirects, unready documents, controlled loads and subresources
cannot supply a candidate for a public document.

Intersect all enforced header policies, including comma-separated
policies. Within each policy take the first instance of each directive.
Choose script-src-elem, then script-src, then default-src. An absent
list imposes no restriction. A present list needs 'unsafe-inline' and
can additionally contain 'self'. Block all other expressions, including
nonces, hashes and strict-dynamic. Script attribute policy never
authorizes elements or event handlers.

Only the existing style and image directives and script-src-attr are
otherwise recognized for this decision. Unsupported directives, sandbox
even with allow-scripts, Trusted Types, non-ASCII policy text, enforced
Integrity-Policy and legacy script policy fields veto the candidate.
Report-only policies send no reports. This excludes some otherwise
eligible pages to avoid approximating unsupported checks. The new
classifier keeps no script list after parsing. Existing style and image
decisions remain separate.

## Still required

A candidate clears only the response check. It does not travel over the
current wire. A style mask cannot carry proof of script policy. Taking
a page's own claim of eligibility would let untrusted markup decide.

1. Keep the initial subset to reviewed UTF-8 HTML and bounded, parser-
   inserted classic inline source. Reject unsupported document policy,
   ambiguous source context and unavailable policy evidence before VM
   entry. Keep styles subject to both existing masks. No modules,
   external source, dynamically inserted code, event attributes or
   string compilation.
2. Bind the document bytes, policy, operation and current generation in
   an explicitly versioned path. Reject missing or stale results and
   stop on cancellation or replacement. Send no paths, profile records,
   credentials or arbitrary descriptors to scripts.
3. Build a separate disposable worker using the [reserved VM](224-vm-queue.md)
   and [engine fixes](253-script-engine.md). The compiled fixture
   observer alone cannot enforce admission. The [picked file](235-local-file.md)
   package has a file grant and a different policy and cannot serve as
   public launch authority.
4. Repeat the [S1–S3 checks](../gates.md) for the actual signed launch,
   with no worker file or network access, no cross-document state,
   verified limits, cancellation, termination and bounded replies.
   Verify before delivering any document. Refuse on missing evidence.
5. Review the final build and record the evidence before activation.
   To include scripts on a first load, complete these checks and name
   script execution in the final page and build approval request.

No public worker launch, browser switch, protocol change or deployment
in this step. See [checks](../verification/network.md#inline-script-response-policy)
and [results](../progress.md#inline-script-policy).

[ADR 273](273-script-document.md) adds offline document checks. It leaves process binding and activation open.

[ADR 274](274-script-handoff.md) checks one opening in memory. Authentication of real process endpoints remains open.

[ADR 293](293-static-script-guard.md) checks for accidental inclusion of the script bindings in the static trial.

[ADR 328](328-page-scripts.md) activates page scripts in the local HTTPS browser and widens the subset.
