# 149 · Personal self-audit

**2026-12-22 · M4 · F02–F03, S01–S04 · Accepted for personal use**

## Decision

Ayan chose the review model because “a self audit is enough for a personal browser. Realistically nobody else is using this except me.”
For this personal build the project will perform the [self-audit](../gates.md#personal-self-audit)
locally. This supersedes the external reviewer or commission in
[ADR 105](105-audit-scope.md#signed-build-and-closure) and the corresponding
reviewer requirement in [ADR 139](139-apple-inputs.md). No outside contact,
sharing of source or paid engagement. Distribution remains a separate
decision. Keep the other [maintenance obligations](054-broker-trust.md#maintenance-and-scope).

An implementer reviewing their own work may miss a familiar assumption.
Counter that risk by recording the assumption, tracing it through the
exact build and checking both accepted and refused inputs. Where two
checks share code, say so. Keep separate references and kernel observations
where available. Treat published audits as evidence only for what they
actually cover. Matching an archive alone cannot establish that its
integration is safe. Keep audited crypto and certificate libraries, with
no homegrown replacement. The [review record](../self-audit.md) identifies
where the evidence ends.

## Limited certificate experiment

Ayan approved the [offline option](103-certificate-status.md) for an
additional macOS Security.framework veto. Tests may use synthetic or
historical public certificates only. Disable fetching before evaluation.
No keychain changes, public loads, automatic requests or production use.
A platform result may never rescue a webpki refusal. Verify the exact
chain, name, time, positive status and CT evidence separately. Missing
evidence keeps [public admission](135-status-veto.md) closed.

[ADR 160](160-trial-maintenance.md) later authorized a separate manual
maintenance command for two publishers only. At this earlier decision,
no revocation or log-list feed had approval. If offline evidence cannot
meet freshness requirements, identify the publishers, update interval,
storage, authentication and rollback policy before proposing one. A
planned GET for a user-selected document grants no update authority.
