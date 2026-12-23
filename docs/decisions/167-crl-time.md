# 167 · Signed CRL timing and publication cutoff

**2026-12-22 · M4 · F03, S04 · Manual maintenance only**

The first [manual attempt](160-trial-maintenance.md) discarded both
unaccepted CRLs. Their digests and lengths cannot establish the signing
times, whether the signatures checked or which rule refused each one.
Do not infer an endpoint change or a new age limit from those results.
Keep the existing issuer pins, destinations and one-batch allowance.

## Signed time observation

After [the issuer check](159-issuer-check.md) verifies the pinned
certificate, signature and whole DER input, ask OpenSSL for a small
report of the issuer, lastUpdate and nextUpdate in ISO UTC form. Match
the expected subject and both complete fields. Convert the two dates
without reading the system clock. The [time check](../../maintenance/trial/crl_time.py)
distinguishes an invalid interval, a future issue, expiry and excessive
age. Equality with expiry or age 86,400 seconds fails. Preserve only the
two signed seconds and a fixed category on a qualifying refusal. Never
print a tool diagnostic or label unchecked bytes as authenticated.

On a fresh result, continue to check the full report including authority
key, number, extensions and entries. Require identical dates from both
renderings. This costs a separate local invocation and checks two output
formats from the same library. It cannot independently validate OpenSSL.
A signed date for an unsupported list cannot establish applicability or
revocation status. Only a complete success can participate in staging.
A date inferred from retrieval or an HTTP cache header would leave the
issuer's signing time unknown.

## Publication

The initial complete-set check preceded repeated verification, encoding
and the synchronous file write. A short list could expire during that
work. Sample the clock again after syncing the private candidate and
immediately before replacing the record. Reject clock regression, CRL
age, signed expiry and CT age at that point. Preserve the charged attempt
and any preceding pair on refusal. This check cannot make time and a
filesystem rename atomic. At use, each record still requires a current
review and freshness check. [ADR 170](170-ct-window.md) checks the full
publication interval at each cutoff. No previously accepted set authorizes a
request. The browser and its trust store have no connection to this code.

The [controls](../../maintenance/trial/test_freshness.py) use pinned
synthetic lists, altered local display text, an injected clock and
temporary state. See the [offline procedure](../verification/network.md#manual-trial-evidence).
