# 036 · Outbound authority belongs only to the broker

**Approved by Ayan · 2026-12-21, 20:50 ET · F01–F04, S01–S04**

Ayan authorized outbound access for a separately sandboxed broker. It may
perform DNS resolution and user-initiated public HTTPS GETs, including
same-origin CSS and images, after isolation checks. The shell, renderer
and script worker remain offline. No logins, submissions, public scripts,
downloads, ambient credentials, cookies or automatic fallback. Keep the
existing address and redirect restrictions. This decision grants no release
or distribution authority.

The alternative of giving the host network authority would put its UI and
local records in the network trust boundary. A separate identity and process
require validated messages and cancellation but keep those privileges apart.

**Activation remains blocked.** A new process under the same renderer identity
can observe a prior empty filename. The [file growth limit](035-worker-limits.md)
cannot remove that channel. Require a working isolated renderer with negative
cross-document tests, the signed [gate checks](../gates.md), and review of
trust roots, resource budgets and static policy before any public load.
A successful offline test or an outbound entitlement alone is insufficient.

[ADR 272](272-inline-script-policy.md) records the later public script approval. The static path and existing process grants remain unchanged.
