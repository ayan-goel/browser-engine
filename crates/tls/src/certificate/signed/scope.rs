//! One direct, all-reasons point for an end entity. The URI is signed
//! name data, never a network destination. See RFC 5280 §6.3.3(b,d).
use super::super::transparency::{
    der::{Der, OCTETS, OID, SEQUENCE, only},
    leaf_extensions,
};

pub(in crate::certificate) const M01: &[u8] = b"http://crl.e2m01.amazontrust.com/e2m01.crl";
const POINTS: &[u8] = &[0x55, 0x1d, 0x1f];
const BASIC: &[u8] = &[0x55, 0x1d, 0x13];

fn name<'a>(fields: &mut Der<'a>) -> Option<&'a [u8]> {
    let full = only(fields.optional(0xa0)?, 0xa0)?;
    let uri = only(full, 0x86)?;
    match uri {
        M01
        | b"http://crl.e2m02.amazontrust.com/e2m02.crl"
        | b"http://crl.e2m03.amazontrust.com/e2m03.crl"
        | b"http://crl.e2m04.amazontrust.com/e2m04.crl" => Some(uri),
        _ => None,
    }
}

pub(in crate::certificate) fn issuing(value: &[u8]) -> Option<&[u8]> {
    let mut fields = Der(only(value, SEQUENCE)?);
    let uri = name(&mut fields)?;
    // The only optional suffix is onlyContainsUserCerts TRUE. No reason
    // mask, indirect issuer, additional name or explicit default can fit.
    matches!(fields.0, [] | [0x81, 1, 0xff]).then_some(uri)
}

pub(in crate::certificate) fn matches_issuer(pin: [u8; 32], encoded: &[u8]) -> bool {
    // Only the installed certificate pin selects a publisher. The HTTP
    // name in the signed list is compared as bytes and never fetched.
    let Ok((host, path)) = crate::SecurityFile::Revocations(pin).endpoint() else {
        return false;
    };
    issuing(encoded) == Some(format!("http://{host}{path}").as_bytes())
}

pub(in crate::certificate) fn covers(leaf: &[u8], expected: &[u8]) -> Option<()> {
    let mut extensions = Der(leaf_extensions(leaf)?);
    let (mut point, mut basic) = (false, false);
    while !extensions.finished() {
        let mut fields = Der(extensions.optional(SEQUENCE)?);
        let kind = fields.optional(OID)?;
        let critical = fields.optional(1);
        let value = only(fields.0, OCTETS)?;
        match kind {
            POINTS => {
                if point || critical.is_some() {
                    return None;
                }
                // One exact fullName. A second DP, cRLIssuer or reasons
                // field could describe a different or incomplete scope.
                let mut dp = Der(only(only(value, SEQUENCE)?, SEQUENCE)?);
                if name(&mut dp)? != expected || !dp.finished() {
                    return None;
                }
                point = true;
            }
            BASIC => {
                // An absent extension or the empty sequence means cA FALSE.
                if basic || !matches!(critical, None | Some([0xff])) || value != [0x30, 0] {
                    return None;
                }
                basic = true;
            }
            _ => {}
        }
    }
    point.then_some(())
}
