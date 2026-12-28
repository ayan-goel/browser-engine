# 093 · A complete network child that nothing ships

**M4 component, not activated · 2026-12-22 · F01–F04, N01–N05, S01–S04**

This builds the broker half of [ADR 092](092-page-path.md) up to, but not
including, activation. The original code targeted one public HTTPS
document with its same-origin sheets and images. [ADR 135](135-status-veto.md)
now prevents the public TLS path from authorizing any GET without
authenticated revocation and CT evidence. No app, study or test builds that executable
and no target holds a network entitlement. [ADR 036](036-broker-authority.md)
still blocks public loading. No public request has been made.

## Socket authority

The [adapter](../../crates/broker/src/sockets.rs) replaces the uninhabited
receiver of [ADR 037](037-controlled-connector.md#inactive-socket-boundary).
It needs an `Authority` value, which it consumes. The value cannot be cloned
and one process can claim it once. The unit-test form reaches loopback only,
so a mistaken test cannot leave the machine. The production form repeats the
[address policy](052-special-addresses.md) beside the system call, so a
driver defect alone cannot reach a private address.

Connect without blocking and poll in slices of at most 50 ms. The standard
library can only connect inside one uninterruptible wait. Running it on a
second thread was rejected because a stop would leave that connection behind.
The cost is one small reviewed unsafe module.

The public driver waits up to the hop's own deadline, 10 s to headers and
30 s in total. The controlled driver keeps its one-second waits, which would
fail ordinary slow servers. There is one connection attempt and no fallback
address. A name whose first address is unreachable therefore fails visibly.

## Resolver

**Ask mDNSResponder through `DNSServiceGetAddrInfo`.** libSystem exports it,
so no library is added. macOS gives three ways to learn the resolver.

| Way | Result |
| --- | --- |
| Read `/etc/resolv.conf` and send UDP | The file itself says most processes do not consult it. It lists plain servers only. Queries would bypass encrypted DNS and split VPN rules. A router address also needs [local network permission](https://developer.apple.com/documentation/technotes/tn3179-understanding-local-network-privacy). Rejected. |
| Read the system's dynamic store | Needs another framework and still leaves this process sending plain DNS. Rejected. |
| Ask mDNSResponder | Uses the settings every other app gets. Chosen. |

What follows from that choice:

- **Freshness.** Ask again for every hop and keep nothing. The service owns
  its cache and drops it on a network change. If an answer is withdrawn
  during a lookup, refuse the whole set.
- **Query IDs, source ports and truncation.** The service owns all three,
  including TCP retry. This process has no UDP code. The paired
  [message parser](030-offline-dns.md) stays for controlled peers.
- **Encrypted DNS and VPN.** The service applies the user's configuration. A
  private answer from a split VPN is refused like any other.
- **Hosts file.** The service honors it. A local override is refused.
- **Sandbox.** The installed profile denies the service's socket without the
  network client entitlement, so one entitlement controls lookup and TCP. A
  signed lookup of local records without it was refused on macOS 27.2.1.

Ask for each family separately. The header leaves the address undefined on
an error, so a joint request could not say which family was empty. End the
lookup with a dot to keep search domains out.

The cost is visibility. This process sees addresses, not messages, so it
cannot compare alias chains. The service can also deliver a set in two
pieces. Wait 10 ms after the last one. A later private answer could be
missed, but the connected address has still passed the policy itself.

## Admission

A scheduler is built for one intent. `Broker::default()` still refuses Live
and `Broker::public()` refuses everything else. Refuse numeric hosts because
the [TLS profile](020-tls.md) authenticates names only.

**Queries are allowed on public addresses.** The controlled pipe still
refuses them. A document query comes from the user or from the same origin's
redirect. A sheet or image query goes back to the origin that wrote it, and
no scripts, cookies or forms can add to it. Refusing them would break common
version suffixes. Queries never enter history, logs or errors. Refuse a
fragment on the pipe, since the shell owns it.

## Clock and trust age

Accept a wall clock only from 2026-12-22 04:59 UTC, when the roots were
[compared](054-broker-trust.md#source-comparison), through 90 days later
(2027-03-22 04:59 UTC). Check before the lookup and judge certificates at that
same reading. An early clock could revive an expired certificate. A late one
means the clock is wrong or the roots are stale, and both stop the load.
Ninety days is a local choice that forces a review each quarter. Move the
date only with a new root comparison. The user sees a certificate failure.

A clock wrong by less than the window is not detected. The later
[offline exclusions](103-certificate-status.md) establish neither current
revocation status nor certificate transparency.

## Keeping it out of builds

The code compiles only in unit tests or under `--cfg network_child`. A Cargo
feature was rejected in ADR 037 because unification could enable it. The
executable also requires a feature, which fails to compile by itself.
[One recipe](../../tests/network-child.mk) builds it into its own directory.
The [guard](../../tests/network-child.sh) refuses any other recipe that names
it, an app dependency on the broker, a tracked network entitlement and any
built artifact that contains the child. The app and study builds run it.

[ADR 244](244-live-path-app.md) later allowed two more scripts to name this
child and one file to hold the network grant, all for a separate trial app.

## What activation still needs

1. **Owner gates.** M2 accepted, [local signing](086-production-launch.md)
   decided, and the denials and N2, N3, S2 and S3 checks of
   [ADR 092](092-page-path.md#activation) passed on that build.
2. **The entitlement.** Add `com.apple.security.network.client` to Broker.xpc
   only, in a separate target. The child inherits it. Change the guard in the
   same commit.
3. **The parent side of the pipe.** [Replies](../../crates/broker/src/ipc/reply.rs)
   and the [host](../../crates/broker/src/ipc/host.rs) accept the fixture
   origin only. They need the public rule the child uses. Their 5 s exchange
   limit must cover a 30 s fetch.
4. **A production Broker.xpc** that pins and launches this executable. The
   study service launches the controlled one.
5. **Page sizes.** The pipe still caps HTML at 16 KiB, a sheet at 64 KiB and
   a document at 1 MiB.
6. **Response headers.** The [policy](070-static-response-review.md) refuses
   every field it does not know. `Strict-Transport-Security`, `Set-Cookie` and
   `Content-Security-Policy` each fail a page today. Review more fields or
   choose a first page that sends none of them.
7. **Trust review** as ADR 054 requires, repeated for the trial date, and a
   renewed address registry comparison.
   [ADR 102](102-trial-review.md) records a partial independent comparison
   without advancing the clock or clearing a trial.
8. **First checks with the entitlement on the Mac.** A real lookup and
   public connection, a VPN and an encrypted DNS profile, and no local
   network prompt.
9. **Accepted gaps, or fixes.** No system proxy or iCloud Private Relay, so a
   site sees the Mac's address and proxy-only networks fail. No second
   address if the first is unreachable. TLS offers P-256 and one cipher only.

## Resolver roadmap

On December 22 at 15:33 ET, Ayan chose macOS resolution for the first
live reads. Leave it as the default. After M4, add a choice of resolver
under M6. A person relying on split DNS or encrypted DNS must be able to
keep the system path. Do not silently switch resolvers on failure.

The in-house option can reuse the [DNS wire parser](030-offline-dns.md).
Before enabling it, review endpoint selection, transport privacy and
cancellation. Test VPN and encrypted DNS behavior and reapply all address
exclusions and numeric peer checks. Keep network authority inside the
broker. This roadmap adds no capabilities to M4.

[ADR 308](308-dns-completion.md) requests explicit negative results for each family.
