# Trial runbook

**Historical.** The live page loaded on December 28. Use [reusable HTTPS](decisions/311-reusable-https.md) for current work.

**2026-12-28 · Revision 1.60 · M4 · First app retired, one document per reviewed attempt**

This is for the one approved page on Ayan’s Mac.
It approves nothing. [First load](first-load.md) explains why each item exists.

**The default is to stop.** Each step has one expected result. On anything
else, including a warning, a missing line or doubt, stop. Do not retry, edit
a check, clear the record or try another address. Keep the output, change
nothing and report it. A failed batch still uses up its 24 hours.
The [one M01 retry](#one-m01-retry) is the sole exception for a
specific earlier failure. It cannot itself be retried.

[Ayan approved preparing and signing](decisions/301-trial-signing-consent.md)
once the other prerequisites pass. Keep the app closed through step 11.

## Operator

On December 28 at 10:59 Pacific, Ayan said:

> Okay I just give you permission to run things yourself. I dont wanna run stuff. Just be careful obviously dont do anything stupid or dangerous

> And stop immediately and text me the second something weird or suspicious happens

The operator runs the commands and types the existing terminal
confirmation. This changes who operates the trial. It gives no
additional site, service, publisher or script access. For this page
only, the operator can run one new attempt after diagnosing the last
outcome, fixing it, reviewing the change, passing both complete suites
on the same tree and merging. The private build and all its checks
repeat. No unattended loop. See [ADR 309](decisions/309-trial-operator.md).

On any unexpected behavior, connection, address, permission prompt,
check mismatch or process that fails to exit, stop immediately,
close the trial if open, and alert Ayan by text through the lead.
Run nothing else until cleared. Never approve a prompt or press Retry.

## Stop here today

Steps 1 to 8 are complete. Do not repeat the download. Stop before
step 9 unless [ADR 307](decisions/307-preparation-review.md) applies
to this exact source, snapshot and machine. This review requires
both complete suites to pass on the same tree, inspection of the
signed offline record and merge **before** preparation.

The [first signed attempt](progress.md#trial-dns-and-single-submission)
stopped at DNS. The app, network child and its private bundle copy were
retired. The original evidence, receipt and spent record remain. Never
reopen that build. For the corrected attempt recheck the same original
record and receipt, then use step 9 to create a new private copy only
after the reviewed correction passes. Keep each spent marker separately.

| Preparation check | Evidence and remaining stop |
| --- | --- |
| Trial-day trust comparison | [Updated roots and exclusions](self-audit.md#december-28-offline-review), [saved path and CT](progress.md#ct-schema-identity-and-state-revisions). Recheck the same pins, receipt, signature dates and lifetime. |
| Network recipe | [Source and refusal checks](self-audit.md#packaging-and-launch). The first network-enabled package is retired. Stop after signing for inspection and exact comparison. Never execute step 12 to test readiness. |
| Self-audit, versions and signed checks | [Preparation review](self-audit.md#static-trial-preparation-review), [release fix](decisions/305-confirmed-release.md) and [restart](decisions/306-signed-restart.md). Require the signed controls on this tree and again on the private source. |

The first expiry is 2026-12-29 05:14:36 UTC. Do not use a different
batch, machine, issuer, page or unreviewed release. Keep the original stop on
any difference. Receipt and review times use UTC.

Never let these happen, whatever a step says:

- No page contents fetched by any tool. Checks before the load read
  certificates only. HEAD answers 403 there, so it shows no useful headers.
- No Norton setting, macOS setting, keychain or trust change.
- No publisher data in git, chat or a shared folder.
- No network permission on any build but the one approved on the day.

## Before each batch

Run everything in one Terminal window, from a clean checkout of the
reviewed commit. Set its path and full commit first.

```sh
cd "<clean checkout>" && REVIEWED="<40-character commit>"
```

**1. Source.**

```sh
git status --porcelain; test "$(git rev-parse HEAD)" = "$REVIEWED" && echo same
```

Expect exactly `same`. Stop if any file is listed.

**2. Offline tests.**

```sh
/opt/homebrew/bin/python3 -IB -m unittest discover -s maintenance/trial
shasum -a 256 -c crates/tls/tests/issuers/SHA256SUMS tests/ct-reference/SHA256SUMS
```

Expect `Ran 84 tests`, then `OK`, then four lines ending in `: OK`.

**3. Private record and daily limit.** This prints no evidence.

```sh
(cd ~/Library/BrowserEngineTrialEvidence && ls -A && stat -f '%Sp %l' . record.json)
/opt/homebrew/bin/python3 -IB -c 'import json,pathlib,time
r=json.loads((pathlib.Path.home()/"Library/BrowserEngineTrialEvidence/record.json").read_text())
print("snapshots",len(r["snapshots"]),"due",time.time()-r["attempt"]>=86400)'
```

Expect `record.json`, a line starting `drwx------`, the line `-rw------- 1`
and `snapshots 0 due True`. For the one authorized retry use the exact alternative in the retry section below. From the second batch on, `apple_policy.md` and
`schema.json` are listed too. Stop on any other file, permission or count.

**4. Clock.** Run `date -u` and compare it with a phone. Stop if they differ
by more than a minute. Do not change the clock.

**5. Certificate.** One TLS connection, with no HTTP request.

```sh
D=$(mktemp -d) && chmod 700 "$D" && H=valid.rootca3.demo.amazontrust.com
O=/opt/homebrew/opt/openssl@3/bin/openssl
"$O" s_client -connect "$H:443" -servername "$H" -verify_hostname "$H" \
  -verify_return_error -CAfile /private/etc/ssl/cert.pem -tls1_3 \
  -ciphersuites TLS_AES_128_GCM_SHA256 -groups P-256 -alpn http/1.1 \
  -showcerts </dev/null >"$D/out" 2>"$D/err"; echo "exit $?"
awk -v d="$D" '/BEGIN CERT/{n++; p=1} p{print > (d "/" n ".pem")} /END CERT/{p=0}' "$D/out"
grep -E '^(Verif|ALPN|New,)' "$D/out"
for n in 1 2; do "$O" x509 -in "$D/$n.pem" -outform DER | shasum -a 256; done
"$O" x509 -in "$D/1.pem" -noout -dates -ext crlDistributionPoints | sed 's/ *$//'
# For ordinary batches only, remove the temporary directory here.
# Keep it for the one M01 retry until its scope check and receipt.
```

Expect, in order:

```text
exit 0
Verification: OK
Verified peername: valid.rootca3.demo.amazontrust.com
New, TLSv1.3, Cipher is TLS_AES_128_GCM_SHA256
ALPN protocol: http/1.1
Verify return code: 0 (ok)
a6808c1e93019272af1a19be025b266d6e432c7af4d53fa5fd33ce286d2ab4b0  -
332b101539fa89ca4e228719fe5287ab6869af31ab21cbf110f5dd3c5994c1c7  -
notBefore=Dec 26 00:00:00 2026 GMT
notAfter=Mar  2 23:59:59 2027 GMT
X509v3 CRL Distribution Points:
    Full Name:
      URI:http://crl.e2m01.amazontrust.com/e2m01.crl
```

Stop if the first digest differs. Amazon renewed the page's certificate, and
the [leaf checks](decisions/241-issuer-m04.md#the-leaf-seen-there) must be
repeated. If the second differs, its issuer must be [one of the pinned ones](decisions/258-first-load-answers.md#sister-issuers).
Use that name in place of `e2m01` below, after the same review. Otherwise stop.

## Batch 1, for review only

[Done on 2026-12-26](decisions/258-first-load-answers.md#first-batch). Its review is recorded, so
continue with step 8.

**6. Fetch once.** Do this only after steps 1 to 5 passed within the hour.

```sh
R=~/Library/BrowserEngineTrialReceipts; mkdir -p -m 700 "$R" && chmod 700 "$R"
F="$R/$(date -u +%Y%m%dT%H%M%SZ).txt"
(umask 077; env -i PATH=/usr/bin:/bin LC_ALL=C /opt/homebrew/bin/python3 -IB -c \
  'import sys; sys.path.insert(0,"maintenance/trial"); import refresh; refresh.main()' \
  --before-offline-trial e2m01 >"$F" 2>&1; echo "exit $?" >>"$F"); cat "$F"
```

Expect these lines. Capitals stand for a value that varies.

```text
rootca3 SIZE SHA256
rootca3 signature and dates accepted ISSUED EXPIRES
rootca3 fetched at SECOND
e2m01 SIZE SHA256
e2m01 signature and dates accepted ISSUED EXPIRES
e2m01 fetched at SECOND
apple SIZE SHA256
apple fields ['$schema', 'assetVersion', 'assetVersionV2', 'operators', 'version']
apple version VERSION
apple assetVersion ASSET
apple assetVersionV2 ASSET
apple layout [NAMES] [DATES]
apple fetched at SECOND
schema SIZE SHA256
schema fields [NAMES]
schema kept for review
apple_policy SIZE SHA256
apple_policy policy notices [TEXT]
apple_policy kept for review
No new snapshot accepted. unreviewed CT list or reuse terms
exit 1
```

`exit 1` is right here. Batch 1 must never keep a set. The corrected
receipt includes the `$schema` key. Keep the original receipts unchanged.
The schema may also print its own version lines.

| Line | Meaning | Do |
| --- | --- | --- |
| `refused (…)` or `CRL …` on either list. The braces name what it holds | Expired, future or outside our profile | Stop |
| `HTTP 403` or another status | The publisher refused | Stop |
| `SSLCertVerificationError` | Norton or something else may be intercepting | Stop. Do not pause Norton |
| Another name under `apple fields` | The list has a field we refuse | Stop. Review the reader first |
| `incomplete publisher set` | One source above failed | Stop |
| `version` below 525 or `assetVersion` below 33 | Older than the first batch | Stop |
| `Staged one verified offline snapshot` | A review already exists | Stop. The source is not the reviewed one |

**7. Review.** Print the kept schema and policy. Each reads one private file.

```sh
/opt/homebrew/bin/python3 -IB maintenance/trial/schema.py | less
/opt/homebrew/bin/python3 -IB maintenance/trial/schema.py policy | less
```

Expect first lines that equal the receipt's `schema` and `apple_policy` lines. Stop
if one differs. A person then compares the schema with the
[field table](decisions/240-trial-evidence.md#reading-the-list), reads the
policy and copies the digests and versions into one
[`APPROVED` entry](decisions/238-ct-freshness.md#what-a-reviewer-must-fill-in).
This goes in its own reviewed commit, which also changes the test that
requires `None`. That commit becomes `REVIEWED`. Stop if anything is unclear.

## Batch 2, on the trial day

**8. Fetch again,** at least 24 hours after batch 1. Repeat steps 1 to 5,
where step 2 prints the test count of the new commit. Then run step 6 once.
Expect the same lines with the same digests for `apple`, `schema` and
`apple_policy`, but without the last two. The end must be:

```text
Staged one verified offline snapshot
exit 0
```

Stop on `unreviewed publisher set`. A source changed since the review, so
batch 1 starts over. Then find the deadline.

```sh
/opt/homebrew/bin/python3 -IB -c 'import json,pathlib,time
s=json.loads((pathlib.Path.home()/"Library/BrowserEngineTrialEvidence/record.json").read_text())["snapshots"]
c=s[0]; ends=[c["ct"]["fetched"]+604800]
for k in ("rootca3",c["authority"]): ends+=[c[k]["fetched"]+86400,c[k]["expires"]]
print("snapshots",len(s)); print("minutes left",int(min(ends)-time.time())//60)'
```

Expect `snapshots 1` and at least `minutes left 120`. Stop if it is less.
Waiting for a new batch takes another day.

## One M01 retry

**Spent.** The December 28 05:14:36 UTC retry passed. These instructions
record what was done. They do not authorize another connection.

The December 28 04:04:18 UTC attempt refused a critical issuing
distribution point. [ADR 302](decisions/302-m01-scope.md) records
permission for one retry after review, both suites and merge. Start
from that clean reviewed commit. Repeat steps 1–5 in the same shell,
including a current phone comparison. Only the spacing check in step 3
changes. Require `snapshots 0 due False`, then run this additional check.

```sh
/opt/homebrew/bin/python3 -IB -c 'import json,pathlib,time
r=json.loads((pathlib.Path.home()/"Library/BrowserEngineTrialEvidence/record.json").read_text())
print("one retry", r["snapshots"]==[] and r["attempt"]==1798430658 and 0<int(time.time())-r["attempt"]<86400)'
```

Expect `one retry True`. Do not change the record. Check the certificate
against every step 5 field and retain that connection's leaf in the
private temporary directory. Do not reconnect. Convert it to DER,
check the reviewed digest, direct URI and end-entity role, then run
the one-time command instead of step 6.

```sh
"$O" x509 -in "$D/1.pem" -outform DER -out "$D/leaf.der"
/opt/homebrew/bin/python3 -IB -c 'import sys; sys.path.insert(0,"maintenance/trial"); import scope; scope.check_leaf(sys.stdin.buffer.read(65536)); print("scope matched")' <"$D/leaf.der"
```

Expect only `scope matched`. If all preflight checks passed within
the hour, run once. Reserve the next day before any publisher request.

```sh
R=~/Library/BrowserEngineTrialReceipts
F="$R/$(date -u +%Y%m%dT%H%M%SZ).txt"
(umask 077; set -C; env -i PATH=/usr/bin:/bin LC_ALL=C /opt/homebrew/bin/python3 -IB -c \
  'import sys; sys.path.insert(0,"maintenance/trial"); import refresh; refresh.main()' \
  --retry-m01 e2m01 <"$D/leaf.der" >"$F" 2>&1; echo "exit $?" >>"$F")
```

Keep the receipt private. Apply every step 8 check including the
deadline. Remove only the temporary step 5 directory on success.
Any other result stops the run. Leave the bundle empty until the
[other gates](#stop-here-today) are closed in a reviewed commit.

## The single load

Keep one Terminal window for steps 9 to 12 and set these once.

```sh
umask 077
export TRIAL_PAGE=https://valid.rootca3.demo.amazontrust.com/
export TRIAL_EVIDENCE_DIR=~/Library/BrowserEngineTrialBundle
RECEIPT="<path of the batch 2 receipt from step 8>"
P=crates/platform-macos/LivePath
```

**9. Fill the bundle.** This checks the staged set, the review, both
signatures, all dates and the receipt again. It writes three private files
to a new folder and prints one Rust constant without any publisher bytes.

```sh
/opt/homebrew/bin/python3 -IB maintenance/trial/bundle.py "$TRIAL_PAGE" "$RECEIPT" >"$TRIAL_EVIDENCE_DIR.rs"; echo "exit $?"
grep -E 'host|path|fetched|version' "$TRIAL_EVIDENCE_DIR.rs"; ls -l "$TRIAL_EVIDENCE_DIR"
```

Expect `exit 0`, this page's host and path, the fetch second of batch 2 and
three files with mode `-rw-------`. Stop on `No bundle.` with any reason.

The operator then replaces the `None` line of
[material.rs](../crates/tls/src/certificate/trial/material.rs) with that text
and changes the last check of [trial-evidence.sh](../tests/trial-evidence.sh)
and both the Rust and Python checks that expect an empty bundle,
in one reviewed local commit. Keep explicit empty-bundle refusals
and add exact positive checks for the reviewed material. It holds
digests, dates and the page, never a publisher's file. Set
`export TRIAL_COMMIT="$(git rev-parse HEAD)"` and confirm it is the reviewed
commit. Then ask the [lock](decisions/244-live-path-app.md#the-locked-recipe).

```sh
rm "$TRIAL_EVIDENCE_DIR.rs"; python3 -IB $P/ready.py
```

Expect `One page, one commit and matching evidence:` and the page. The public
source still prints `Trial build refused. the evidence bundle is empty`.
That result on a private candidate means stop.

**10. Build and sign.** First repeat every offline check on this commit, with
no network permission. Then build the one trial app. Only its broker service
gets permission to connect out. This does not open it.

```sh
make live-path-test && python3 -B tests/live-path/native.py --signed && echo checked
sh $P/activate.sh
```

Expect `checked`, then a line that starts `Checked five roles, exact grants`
and ends with `App CodeDirectory SHA-256` and the
[64-character signing digest](decisions/278-trial-identity.md), then `Packaged target/live-path/trial/Browser.app`.
Stop on anything else. Items 25, 26 and 27 apply to this exact file.

**11. Verify the exact attempt.** Compare the full reviewed commit,
signed CodeDirectory SHA-256, five-role inventory, evidence, time and
page with the private record. Only
`https://valid.rootca3.demo.amazontrust.com/` has standing permission
for one load per reviewed attempt, with only its own styles and images.
Keep scripts off. A different site needs Ayan's explicit decision.
The December 28 attempt must finish before 20:45 Pacific and retain
the evidence margin below. A rebuilt artifact requires its own full
checks and decision under the [operator rule](#operator).

**12. Load once.** Verify the Mac is accessible and the trial can
be closed immediately. Check remaining minutes and stop below 15.

```sh
sh $P/open.sh
```

It repeats the lock and the permission check, then prints the page, commit and
full app signing digest. Compare all three with the reviewed attempt.
The authorized operator types `open once` and the first 12 characters of the digest.
The signature and inspection must still match. Expect the lock to
confirm the same page again. It [checks the dates](decisions/280-trial-lifetime.md)
on the private bytes and stops below 15 minutes before spending the load. The app then opens
once. Submit the address once and record what item 30 lists. A second run
refuses with `an opened trial`. Never delete that mark to run it again.

- Stop if macOS asks for any permission, including local network access.
- Stop if the address shown is not exactly the approved one.
- Close the app after one result, whether the page, a blank view or an
  error. Do not reload. A refusal is a valid result.

**13. Retire.** After normal closure verify no trial process remains,
compare the signed inventory again and preserve the spent marker in
the private retirement record. Delete the trial app, its child and
its copy of the evidence. The immediate stop instruction takes
priority if anything is suspicious.

```sh
rm -rf target/live-path/trial target/network-child "$TRIAL_EVIDENCE_DIR"
```

Keep the receipts and the private record. Restore the empty bundle
and its guard, then record the result in [progress](progress.md).
