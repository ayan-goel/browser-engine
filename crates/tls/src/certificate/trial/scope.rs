//! One direct, all-reasons point for an end entity. The URI is signed
//! name data, never a network destination. See RFC 5280 §6.3.3(b,d).
use super::super::transparency::{
    der::{Der, OCTETS, OID, SEQUENCE, only},
    leaf_extensions,
};
use super::material::{AUTHORITIES, Material};

const URI: &[u8] = b"http://crl.e2m01.amazontrust.com/e2m01.crl";
const POINTS: &[u8] = &[0x55, 0x1d, 0x1f];
const BASIC: &[u8] = &[0x55, 0x1d, 0x13];

pub(super) fn approved(material: &Material) -> bool {
    let hash = material.issuers[1].certificate_sha256;
    let pin: String = hash.iter().map(|b| format!("{b:02x}")).collect();
    pin == AUTHORITIES[0]
        && material.host == "valid.rootca3.demo.amazontrust.com"
        && material.path == "/"
}

fn name(fields: &mut Der<'_>) -> Option<()> {
    let full = only(fields.optional(0xa0)?, 0xa0)?;
    (only(full, 0x86)? == URI).then_some(())
}

pub(super) fn issuing(value: &[u8]) -> Option<()> {
    let mut fields = Der(only(value, SEQUENCE)?);
    name(&mut fields)?;
    // The only optional suffix is onlyContainsUserCerts TRUE. No reason
    // mask, indirect issuer, additional name or explicit default can fit.
    matches!(fields.0, [] | [0x81, 1, 0xff]).then_some(())
}

pub(super) fn covers(leaf: &[u8]) -> Option<()> {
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
                name(&mut dp)?;
                if !dp.finished() {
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
