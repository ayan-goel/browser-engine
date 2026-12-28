# 308 · Require a result for each address family

**2026-12-28 · M4 · F02–F03, A03, S02, V01–V04**

Two explicit submissions during the [first attempt](../progress.md#trial-dns-and-single-submission)
timed out. The Mac resolver returned three IPv4 addresses. For IPv6,
its first upstream response carried NOERROR, no AAAA record and a
zone authority record. No result reached the IPv6 callback on either
submission. The service ended each lookup at the ten-second deadline.
The second lookup was consistent with cached answers. The trial did
not log IP addresses, TLS records or request bodies.

The [driver](../../crates/broker/src/live.rs) requires the complete
lookup before choosing a numeric peer or starting TCP. A timeout
therefore occurred before TLS and HTTP. The displayed deadline message
alone cannot locate this failure. The timing and callback records
belong to the two Network processes. No site access was needed to
diagnose it.

## Completion rule

Keep the [system service](093-live-broker.md#resolver), absolute name,
one request per family and original deadline. The macOS 27.2 SDK's
`dns_sd.h` documents `kDNSServiceFlagsReturnIntermediates` (0x1000),
the LocalOnly negative-answer control and the undefined callback
fields on error. Without the flag, negative answers can be withheld
while the query remains active. Request them explicitly.

Only NoSuchName and NoSuchRecord can finish an empty family. Ignore
the undefined flags and address on those errors. Reject an error after
an address, any event after an explicit absence, a withdrawal or a
malformed address. Keep the quiet interval. A late change can still
arrive outside it. Two empty families cannot connect. Silence, timeouts
and other errors refuse the entire lookup, even with good IPv4 answers.

Skipping IPv6 or accepting whichever family answers first could lose
a disallowed address. Waiting longer would extend the delay without
requesting the missing notification. The callback change costs no new
authority and keeps numeric pinning and address screening on each hop.
It can refuse additional ambiguous results. Do not follow a CNAME
or another record from the application.

See [local controls](../verification/network.md#negative-dns-answers)
and [the one-document rule](309-trial-operator.md).
