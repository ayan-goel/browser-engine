# 052 · Special-purpose address exclusions

**Adopted for offline M4 · 2026-12-21 ET · F01–F02, N2**

The [ADR 016 review](016-resource-boundary.md#review) covers the
[shared address check](../../crates/resources/src/address.rs) at `15c3b9e`
and the four exclusions added in revision 0.16-address-review.1. Retain the
[broker gate](036-broker-authority.md). A numeric candidate confers no authority.

## Registry evidence

Retrieved both IANA XML documents on 2026-12-21 ET (2026-12-22 04:48 UTC).
The update dates below come from the XML `updated` elements. Hashes cover
the response bodies. The [test table](../../crates/resources/src/dns/tests/special.rs)
keeps each prefix in registry order, splitting the two NAT64 discovery
addresses in one IPv4 row and retaining nested and terminated entries.

| IANA source | Updated | Rows | Prefixes | SHA-256 |
| --- | --- | ---: | ---: | --- |
| [IPv4 Special-Purpose Address Space](https://www.iana.org/assignments/iana-ipv4-special-registry/iana-ipv4-special-registry.xml) | 2026-12-08 | 25 | 26 | `0f89fc12d6993f0ceb55565add3674fa4b2b45d36a1fb541afc132469b3f0c3c` |
| [IPv6 Special-Purpose Address Space](https://www.iana.org/assignments/iana-ipv6-special-registry/iana-ipv6-special-registry.xml) | 2025-10-09 | 25 | 25 | `660acf0201b462b8d820605ba1cb20c4ed216acd883ee4a55a17453d73d4c3aa` |

## Decision and exceptions

Exclude all reviewed prefixes for literals and every supplied answer.
IANA describes whether packets can travel beyond an administrative domain.
That property alone cannot establish that a special service is an ordinary
HTTPS destination. Allowing globally reachable assignments would admit
protocol-specific peers and could permit translation to another address.
The conservative choice also blocks legitimate HTTPS services in these ranges.

| IANA Globally Reachable | Prefixes | Disposition |
| --- | --- | --- |
| True | `192.31.196.0/24` (AS112), `192.52.193.0/24` (AMT), `192.175.48.0/24` and `2620:4f:8000::/48` (direct delegation AS112) | Newly denied. All four were admitted at the base revision. |
| True | `192.0.0.9/32`, `192.0.0.10/32` | Keep the entire `192.0.0.0/24` excluded, including PCP and TURN anycast. |
| True | `64:ff9b::/96` | Retain the outer IPv6 restriction, which excludes this translation prefix. |
| True | `2001:1::1/128`, `2001:1::2/128`, `2001:1::3/128`, `2001:3::/32`, `2001:4:112::/48`, `2001:20::/28`, `2001:30::/28` | Keep all of `2001::/23` excluded, including the more specific assignments. |
| N/A | `2001::/32` (Teredo), `2002::/16` (6to4) | Retain both transition exclusions. |
| Blank | `192.88.99.0/24`, `2001:10::/28` | Keep the deprecated relay and ORCHID reservations excluded. |
| False | All remaining 33 prefixes | Already denied. No protocol exception for loopback or more specific allocation overrides. |

IPv4 also excludes multicast (`224.0.0.0/4`), adjacent to reserved
`240.0.0.0/4`. IPv6 starts with `2000::/3` only. Within it, exclude
`2001::/23`, `2001:db8::/32`, `2002::/16`, `2620:4f:8000::/48` and
`3fff::/20`. This leaves mapped IPv4, unique-local, link-local, multicast
and other space outside the candidate range. Adjacent addresses can still
be denied by an enclosing or neighboring range.

## Newly excluded boundaries

The first and last addresses of each range are denied. Both neighbors remain eligible
for numeric pinning in the offline tests.

| Previous | First | Last | Next |
| --- | --- | --- | --- |
| `192.31.195.255` | `192.31.196.0` | `192.31.196.255` | `192.31.197.0` |
| `192.52.192.255` | `192.52.193.0` | `192.52.193.255` | `192.52.194.0` |
| `192.175.47.255` | `192.175.48.0` | `192.175.48.255` | `192.175.49.0` |
| `2620:4f:7fff:ffff:ffff:ffff:ffff:ffff` | `2620:4f:8000::` | `2620:4f:8000:ffff:ffff:ffff:ffff:ffff` | `2620:4f:8001::` |

## Limits and renewal

Keep the policy static. Runtime registry updates would add I/O and could
change peer selection without review. Repeat the [comparison and boundary tests](../verification/network.md#special-purpose-addresses)
on registry changes and before public activation. A removed entry does
not automatically become eligible. The registries cannot identify private
routes using public space or network-specific translation prefixes.
Resolver selection, actual peer binding and TLS identity still require
integrated review under the [M4 gates](../gates.md#before-adding-network-privilege).
