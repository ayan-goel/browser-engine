# Trial runbook

**2026-12-24 · Revision 0.98-m04.1 · M4 · Not ready to run**

This is for two evidence batches and one page load, by hand, on Ayan's Mac.
It approves nothing. [First load](first-load.md) explains why each item exists.

**The default is to stop.** Each step has one expected result. On anything
else, including a warning, a missing line or doubt, stop. Do not retry, edit
a check, clear the record or try another address. Keep the output, change
nothing and report it. A failed batch still uses up its 24 hours.

## Stop here today

Do not start step 1 until every row is closed in a reviewed commit.

| Open | Why it stops the trial |
| --- | --- |
| Amazon's policy page answered HTTP 403 | Every batch needs all six sources. Ayan has not answered [Q5](first-load.md#questions-for-ayan) |
| No way to read the schema and policies a batch fetched | The [field table](decisions/240-trial-evidence.md#reading-the-list) and the terms cannot be reviewed from a digest |
| No tool moves a staged set into the bundle | Step 9 has no command |
| No trial build, recipe or signed app | Steps 10 to 12 have no command. Items 3 to 5 and 17 to 20 |
| Self-audit, versions and signed checks | Items 21 to 24 |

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

Expect `Ran 59 tests`, then `OK`, then three lines ending in `: OK`.

**3. Private record and daily limit.** This prints no evidence.

```sh
(cd ~/Library/BrowserEngineTrialEvidence && ls -A && stat -f '%Sp %l' . record.json)
/opt/homebrew/bin/python3 -IB -c 'import json,pathlib,time
r=json.loads((pathlib.Path.home()/"Library/BrowserEngineTrialEvidence/record.json").read_text())
print("snapshots",len(r["snapshots"]),"due",time.time()-r["attempt"]>=86400)'
```

Expect `record.json`, a line starting `drwx------`, the line `-rw------- 1`
and `snapshots 0 due True`. Stop on any other file, permission or count.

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
rm -rf "$D"
```

Expect, in order:

```text
exit 0
Verification: OK
Verified peername: valid.rootca3.demo.amazontrust.com
New, TLSv1.3, Cipher is TLS_AES_128_GCM_SHA256
ALPN protocol: http/1.1
Verify return code: 0 (ok)
a4fc9e805c75305fdb4b7be64c32139feccdc5a681a40d37636f404bafef19cb  -
d241192cce57d438986723972dd6f18b5a3a3456a708e8f273d147223ab6fa5d  -
notBefore=Dec 19 00:00:00 2026 GMT
notAfter=Feb 23 23:59:59 2027 GMT
X509v3 CRL Distribution Points:
    Full Name:
      URI:http://crl.e2m04.amazontrust.com/e2m04.crl
```

Stop if the first digest differs. Amazon renewed the page's certificate, and
the [leaf checks](decisions/241-issuer-m04.md#the-leaf-seen-there) must be
repeated. Stop for good if the second differs, because M04 is then not the
issuer that Ayan approved.

## Batch 1, for review only

**6. Fetch once.** Do this only after steps 1 to 5 passed within the hour.

```sh
R=~/Library/BrowserEngineTrialReceipts; mkdir -p -m 700 "$R" && chmod 700 "$R"
F="$R/$(date -u +%Y%m%dT%H%M%SZ).txt"
(umask 077; env -i PATH=/usr/bin:/bin LC_ALL=C /opt/homebrew/bin/python3 -IB -c \
  'import sys; sys.path.insert(0,"maintenance/trial"); import refresh; refresh.main()' \
  --before-offline-trial >"$F" 2>&1; echo "exit $?" >>"$F"); cat "$F"
```

Expect these lines. Capitals stand for a value that varies.

```text
rootca3 SIZE SHA256
rootca3 signature and dates accepted ISSUED EXPIRES
e2m04 SIZE SHA256
e2m04 signature and dates accepted ISSUED EXPIRES
apple SIZE SHA256
apple fields ['assetVersion', 'operators', 'version']
apple version VERSION
apple assetVersion ASSET
apple fetched at SECOND
schema SIZE SHA256
schema fields [NAMES]
amazon_policy SIZE SHA256
amazon_policy policy notices [TEXT]
apple_policy SIZE SHA256
apple_policy policy notices [TEXT]
No reviewed CT list fetch and publisher reuse permissions
No new snapshot accepted. unreviewed CT list or reuse terms
exit 1
```

`exit 1` is right here. Batch 1 must never keep a set. The schema may also
print its own version lines.

| Line | Meaning | Do |
| --- | --- | --- |
| `refused (age)` on `rootca3` | The root's list is over a day old | Stop. Our [24-hour rule](decisions/241-issuer-m04.md#problems-this-exposed) may be impossible to meet. Ask Ayan. Never relax it here |
| `refused (…)` or `CRL …` on either list | Expired, future or outside our profile | Stop |
| `HTTP 403` or another status | The publisher refused | Stop |
| `SSLCertVerificationError` | Norton or something else may be intercepting | Stop. Do not pause Norton |
| Another name under `apple fields` | The list has a field we refuse | Stop. Review the reader first |
| `incomplete publisher set` | One source above failed | Stop |
| `version` below 525 or `assetVersion` below 33 | Older than the first batch | Stop |
| `Staged one verified offline snapshot` | A review already exists | Stop. The source is not the reviewed one |

**7. Review.** A person compares the schema with the
[field table](decisions/240-trial-evidence.md#reading-the-list), reads both
policies and copies the digests and versions into one
[`APPROVED` entry](decisions/238-ct-freshness.md#what-a-reviewer-must-fill-in).
This goes in its own reviewed commit, which also changes the test that
requires `None`. That commit becomes `REVIEWED`. Stop if anything is unclear.
**There is no way to read the schema from a batch yet.**

## Batch 2, on the trial day

**8. Fetch again,** at least 24 hours after batch 1. Repeat steps 1 to 5,
where step 2 prints the test count of the new commit. Then run step 6 once.
Expect the same lines with the same digests for `apple`, `schema` and both
policies, but without the last three. The end must be:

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
for k in ("rootca3","e2m04"): ends+=[c[k]["issued"]+86400,c[k]["expires"]]
print("snapshots",len(s)); print("minutes left",int(min(ends)-time.time())//60)'
```

Expect `snapshots 1` and at least `minutes left 120`. Stop if it is less.
Waiting for a new batch takes another day.

## The single load

**9. Fill the bundle.** Put the page, digests, fetch second and lowest
versions in the one [compiled constant](decisions/240-trial-evidence.md#what-a-person-must-do-on-the-day).
Include the bytes from a private folder and never commit them. **No command
exists. Stop.**

**10. Build and sign.** One recipe, network permission on the broker only,
then every permission and denial check on that exact file (items 25, 26
and 28). **No command exists. Stop.**

**11. Ask Ayan for the final go.** Send him this, filled in, after steps 1 to
10 passed on the same day:

> Final check. May I open https://valid.rootca3.demo.amazontrust.com/ once,
> with build <commit> and app digest <SHA-256>, before <time>? It may load
> only that page and its own CSS and images. I will retire the build after.

Go on only after a clear yes to **that** page, build and time. No answer, a
question or an earlier yes means stop. If anything is rebuilt, ask again.

**12. Load once.** Check `minutes left` again and stop below 15. Start the
approved app, open the address once and record what item 30 lists. **No
command exists. Stop.**

- Stop if macOS asks for any permission, including local network access.
- Stop if the address shown is not exactly the approved one.
- Close the app after one result, whether the page, a blank view or an
  error. Do not reload. A refusal is a valid result.

**13. Retire.** Delete the trial app and its copy of the evidence whatever
happened. Keep the receipts and the private record. Restore the empty bundle
and its guard, then record the result in [progress](progress.md).
