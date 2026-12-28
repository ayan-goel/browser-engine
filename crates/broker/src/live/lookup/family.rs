use std::io::{self, ErrorKind};
use std::net::IpAddr;

// Values from dns_sd.h in the macOS SDK.
const MORE_COMING: u32 = 0x1;
const ADD: u32 = 0x2;
const NO_SUCH_NAME: i32 = -65538;
const NO_SUCH_RECORD: i32 = -65554;

// The same ceiling the DNS message parser applies to one reply.
const MAX_ANSWERS: usize = 64;

/// Collects one address family. A separate request per family matters: on an
/// error the callback's address is undefined, so a joint request could not
/// say which family had no records.
#[derive(Default)]
pub(super) struct Family {
    addresses: Vec<IpAddr>,
    settled: bool,
    failure: Option<ErrorKind>,
}

impl Family {
    /// `address` is None when the service reported an error or sent a form
    /// other than IPv4 or IPv6.
    pub fn event(&mut self, flags: u32, error: i32, address: Option<IpAddr>, ipv6: bool) {
        if self.failure.is_some() {
            return;
        }
        // Never merge a negative answer with a later address or accept
        // a contradictory update during the quiet interval.
        if self.settled && self.addresses.is_empty() {
            return self.fail(ErrorKind::InvalidData);
        }
        match (error, address) {
            // dns_sd.h leaves flags and address undefined on errors.
            // This dedicated request already identifies the family.
            (NO_SUCH_NAME | NO_SUCH_RECORD, _) if self.addresses.is_empty() => {
                self.settled = true;
                return;
            }
            (0, Some(address)) if flags & ADD != 0 && address.is_ipv6() == ipv6 => {
                if self.addresses.len() == MAX_ANSWERS {
                    return self.fail(ErrorKind::InvalidData);
                }
                self.addresses.push(address);
            }
            // A withdrawal means the network changed under this lookup. Never
            // connect with what is left of the earlier set.
            (0, Some(_)) if flags & ADD == 0 => return self.fail(ErrorKind::ConnectionReset),
            _ => return self.fail(ErrorKind::InvalidData),
        }
        self.settled = flags & MORE_COMING == 0;
    }

    fn fail(&mut self, kind: ErrorKind) {
        self.failure = Some(kind);
    }

    /// The service has nothing more queued. A later event can still arrive.
    pub fn settled(&self) -> bool {
        self.settled || self.failure.is_some()
    }

    pub fn finish(self) -> io::Result<Vec<IpAddr>> {
        match self.failure {
            Some(kind) => Err(kind.into()),
            None => Ok(self.addresses),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const V4: &str = "93.184.216.34";
    const V6: &str = "2606:4700::1111";
    type Set = Result<Vec<IpAddr>, ErrorKind>;

    // The documented callback shapes as flags, error and address. The
    // addresses are synthetic and no service is contacted.
    fn replay(ipv6: bool, events: &[(u32, i32, Option<&str>)]) -> (bool, Set) {
        let mut family = Family::default();
        for &(flags, error, address) in events {
            family.event(flags, error, address.map(|a| a.parse().unwrap()), ipv6);
        }
        (family.settled(), family.finish().map_err(|e| e.kind()))
    }

    fn set(addresses: &[&str]) -> Set {
        Ok(addresses.iter().map(|a| a.parse().unwrap()).collect())
    }

    #[test]
    fn a_family_settles_on_its_last_queued_answer_or_an_absence() {
        assert_eq!(replay(false, &[]), (false, set(&[])));
        assert_eq!(replay(false, &[(3, 0, Some(V4))]), (false, set(&[V4])));
        assert_eq!(
            replay(false, &[(3, 0, Some(V4)), (2, 0, Some("1.1.1.1"))]),
            (true, set(&[V4, "1.1.1.1"]))
        );
        assert_eq!(replay(true, &[(2, 0, Some(V6))]), (true, set(&[V6])));
        // Unknown future flag bits must not change the meaning of these two.
        assert_eq!(
            replay(true, &[(0x4000_0002, 0, Some(V6))]),
            (true, set(&[V6]))
        );
        for absent in [NO_SUCH_NAME, NO_SUCH_RECORD] {
            assert_eq!(replay(true, &[(2, absent, None)]), (true, set(&[])));
        }
    }

    #[test]
    fn withdrawals_errors_and_mixed_families_spoil_the_whole_set() {
        use ErrorKind::{ConnectionReset, InvalidData};
        for (events, expected) in [
            (vec![(3, 0, Some(V4)), (0, 0, Some(V4))], ConnectionReset),
            (vec![(2, 0, Some(V6))], InvalidData),
            (vec![(2, 0, None)], InvalidData),
            (
                vec![(3, 0, Some(V4)), (2, NO_SUCH_RECORD, None)],
                InvalidData,
            ),
            // Service stopped, policy denial and timeout from dns_sd.h.
            (vec![(0, -65563, None)], InvalidData),
            (vec![(0, -65570, None)], InvalidData),
            (vec![(0, -65568, None)], InvalidData),
        ] {
            let mut later = events.clone();
            later.push((2, 0, Some(V4)));
            for events in [events, later] {
                assert_eq!(replay(false, &events), (true, Err(expected)));
            }
        }
    }

    #[test]
    fn absence_has_no_defined_flags_and_cannot_mix_with_an_address() {
        for absent in [NO_SUCH_NAME, NO_SUCH_RECORD] {
            assert_eq!(replay(true, &[(u32::MAX, absent, None)]), (true, set(&[])));
            let mixed = [(0, absent, None), (ADD, 0, Some(V4))];
            assert_eq!(replay(false, &mixed), (true, Err(ErrorKind::InvalidData)));
        }
    }

    #[test]
    fn answers_are_bounded() {
        for (count, valid) in [(63, true), (64, true), (65, false)] {
            let events = vec![(3, 0, Some(V4)); count];
            assert_eq!(replay(false, &events).1.is_ok(), valid);
        }
    }
}
