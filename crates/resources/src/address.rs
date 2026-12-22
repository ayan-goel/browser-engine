use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::UrlError;

// INVARIANT: Literal hosts and every supplied DNS answer use the same policy.
// ADR 052 excludes even globally reachable special-purpose assignments.
// Reachability alone cannot authorize a protocol service or a translated peer.
pub(crate) fn check_public(address: IpAddr) -> Result<(), UrlError> {
    let allowed = match address {
        IpAddr::V4(ip) => public_v4(ip),
        IpAddr::V6(ip) => public_v6(ip),
    };
    allowed.then_some(()).ok_or(UrlError::ForbiddenAddress)
}

fn public_v4(ip: Ipv4Addr) -> bool {
    !matches!(
        ip.octets(),
        [0 | 10 | 127 | 224..=255, ..]
            | [100, 64..=127, ..]
            | [169, 254, ..]
            | [172, 16..=31, ..]
            | [192, 0, 0 | 2, _]
            | [192, 31, 196, _]
            | [192, 52, 193, _]
            | [192, 88, 99, _]
            | [192, 168, ..]
            | [192, 175, 48, _]
            | [198, 18 | 19, ..]
            | [198, 51, 100, _]
            | [203, 0, 113, _]
    )
}

fn public_v6(ip: Ipv6Addr) -> bool {
    // Restrict candidates to 2000::/3 before checking its special assignments.
    // This also excludes mapped IPv4 and the well-known NAT64 prefix.
    let [first, second, third, ..] = ip.segments();
    (0x2000..=0x3fff).contains(&first)
        && !matches!(
            (first, second, third),
            (0x2001, 0..=0x1ff | 0xdb8, _)
                | (0x2002, _, _)
                | (0x2620, 0x4f, 0x8000)
                | (0x3fff, 0..=0xfff, _)
        )
}
