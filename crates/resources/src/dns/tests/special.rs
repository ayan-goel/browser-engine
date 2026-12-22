use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use super::{Error, Get, OWNER, RequestError, Url, UrlError, V4, V6, direct, pin, record, reply};
use Verdict::{Admit, Deny};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Verdict {
    Admit,
    Deny,
}

// ADR 052 pins the two IANA sources. Each row denies the entire prefix.
// Neighbor verdicts are independent of production masks. An enclosing block
// can still deny either side, and the ends of each family never wrap.
const PREFIXES: &[(&str, Verdict, Verdict)] = &[
    ("0.0.0.0/8", Deny, Admit),
    ("0.0.0.0/32", Deny, Deny),
    ("10.0.0.0/8", Admit, Admit),
    ("100.64.0.0/10", Admit, Admit),
    ("127.0.0.0/8", Admit, Admit),
    ("169.254.0.0/16", Admit, Admit),
    ("172.16.0.0/12", Admit, Admit),
    ("192.0.0.0/24", Admit, Admit),
    ("192.0.0.0/29", Admit, Deny),
    ("192.0.0.8/32", Deny, Deny),
    ("192.0.0.9/32", Deny, Deny),
    ("192.0.0.10/32", Deny, Deny),
    ("192.0.0.170/32", Deny, Deny),
    ("192.0.0.171/32", Deny, Deny),
    ("192.0.2.0/24", Admit, Admit),
    ("192.31.196.0/24", Admit, Admit),
    ("192.52.193.0/24", Admit, Admit),
    ("192.88.99.0/24", Admit, Admit),
    ("192.88.99.2/32", Deny, Deny),
    ("192.168.0.0/16", Admit, Admit),
    ("192.175.48.0/24", Admit, Admit),
    ("198.18.0.0/15", Admit, Admit),
    ("198.51.100.0/24", Admit, Admit),
    ("203.0.113.0/24", Admit, Admit),
    ("240.0.0.0/4", Deny, Deny),
    ("255.255.255.255/32", Deny, Deny),
    ("::1/128", Deny, Deny),
    ("::/128", Deny, Deny),
    ("::ffff:0:0/96", Deny, Deny),
    ("64:ff9b::/96", Deny, Deny),
    ("64:ff9b:1::/48", Deny, Deny),
    ("100::/64", Deny, Deny),
    ("100:0:0:1::/64", Deny, Deny),
    ("2001::/23", Admit, Admit),
    ("2001::/32", Admit, Deny),
    ("2001:1::1/128", Deny, Deny),
    ("2001:1::2/128", Deny, Deny),
    ("2001:1::3/128", Deny, Deny),
    ("2001:2::/48", Deny, Deny),
    ("2001:3::/32", Deny, Deny),
    ("2001:4:112::/48", Deny, Deny),
    ("2001:10::/28", Deny, Deny),
    ("2001:20::/28", Deny, Deny),
    ("2001:30::/28", Deny, Deny),
    ("2001:db8::/32", Admit, Admit),
    ("2002::/16", Admit, Admit),
    ("2620:4f:8000::/48", Admit, Admit),
    ("3fff::/20", Admit, Admit),
    ("5f00::/16", Deny, Deny),
    ("fc00::/7", Deny, Deny),
    ("fe80::/10", Deny, Deny),
    // Multicast is outside the special-purpose registries.
    ("224.0.0.0/4", Admit, Deny),
    ("ff00::/8", Deny, Deny),
];

fn boundaries() -> Vec<(IpAddr, Verdict)> {
    let mut cases = Vec::new();
    for &(cidr, before, after) in PREFIXES {
        let (base, length) = cidr.split_once('/').unwrap();
        let length: u32 = length.parse().unwrap();
        let (start, width) = match base.parse().unwrap() {
            IpAddr::V4(ip) => (u128::from(ip.to_bits()), 32),
            IpAddr::V6(ip) => (ip.to_bits(), 128),
        };
        let address = |bits: u128| match width {
            32 => IpAddr::V4(Ipv4Addr::from_bits(bits.try_into().unwrap())),
            _ => IpAddr::V6(Ipv6Addr::from_bits(bits)),
        };
        let mask = (1u128 << (width - length)) - 1;
        assert_eq!(start & mask, 0, "{cidr}");
        let end = start | mask;
        if start > 0 {
            cases.push((address(start - 1), before));
        }
        cases.push((address(start), Deny));
        if mask > 1 {
            cases.push((address(start + mask / 2), Deny));
        }
        if end != start {
            cases.push((address(end), Deny));
        }
        if end < u128::MAX >> (128 - width) {
            cases.push((address(end + 1), after));
        }
    }
    // Also straddle the outer IPv6 admission boundary at 2000::/3.
    for (ip, expected) in [
        ("1fff:ffff:ffff:ffff:ffff:ffff:ffff:ffff", Deny),
        ("2000::", Admit),
        ("3fff:ffff:ffff:ffff:ffff:ffff:ffff:ffff", Admit),
        ("4000::", Deny),
    ] {
        cases.push((ip.parse().unwrap(), expected));
    }
    cases
}

#[test]
fn connector_boundary_verdicts() {
    // The socket adapter checks its numeric peer again immediately before
    // connecting. Exercise that entry point without opening a socket.
    for (ip, expected) in boundaries() {
        assert_eq!(crate::permits_peer(ip), expected == Admit, "{ip}");
    }
}

#[test]
fn literal_boundary_verdicts() {
    for (ip, expected) in boundaries() {
        let host = match ip {
            IpAddr::V4(v4) => v4.to_string(),
            IpAddr::V6(v6) => format!("[{v6}]"),
        };
        let url = Url::parse(&format!("https://{host}/"));
        match expected {
            Deny => assert_eq!(url, Err(UrlError::ForbiddenAddress), "{ip}"),
            Admit => {
                let get = Get::document(url.unwrap()).unwrap();
                assert_eq!(get.pin(&[]).unwrap().peer().ip(), ip);
            }
        }
    }
}

#[test]
fn paired_dns_boundary_verdicts() {
    for (ip, expected) in boundaries() {
        let result = match ip {
            IpAddr::V4(v4) => pin(&direct(1, &v4.octets()), &reply(28)),
            IpAddr::V6(v6) => pin(&reply(1), &direct(28, &v6.octets())),
        };
        let peer = match expected {
            Deny => Err(forbidden()),
            Admit => Ok(ip),
        };
        assert_eq!(result.map(|get| get.peer().ip()), peer, "{ip}");
    }
}

#[test]
fn late_special_answer_invalidates_both_families() {
    for (ip, expected) in boundaries() {
        if expected == Deny {
            let mut a = direct(1, V4);
            let mut aaaa = direct(28, V6);
            match ip {
                IpAddr::V4(v4) => record(&mut a, OWNER, 1, &v4.octets()),
                IpAddr::V6(v6) => record(&mut aaaa, OWNER, 28, &v6.octets()),
            }
            assert_eq!(pin(&a, &aaaa).map(|_| ()), Err(forbidden()), "{ip}");
        }
    }
}

fn forbidden() -> Error {
    Error::Request(RequestError::Url(UrlError::ForbiddenAddress))
}
