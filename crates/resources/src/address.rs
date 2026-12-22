use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::UrlError;

// INVARIANT: Literal hosts and every supplied DNS answer use the same policy.
// Exclude special-purpose ranges conservatively, including transition mechanisms
// that could target a different IPv4 endpoint behind a public-looking IPv6 address.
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
            | [192, 88, 99, _]
            | [192, 168, ..]
            | [198, 18 | 19, ..]
            | [198, 51, 100, _]
            | [203, 0, 113, _]
    )
}

fn public_v6(ip: Ipv6Addr) -> bool {
    // Admit only global unicast space, excluding IETF assignments, documentation
    // prefixes and 6to4. This also rejects mapped, local and multicast addresses.
    let [first, second, ..] = ip.segments();
    (0x2000..=0x3fff).contains(&first)
        && !matches!(
            (first, second),
            (0x2001, 0..=0x1ff | 0xdb8) | (0x2002, _) | (0x3fff, 0..=0xfff)
        )
}
