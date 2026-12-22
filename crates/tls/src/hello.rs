use crate::{
    Error, Result,
    wire::{Reader, message, vector},
};
use ring::{
    agreement,
    rand::{SecureRandom, SystemRandom},
};

const P256: u16 = 23;
const ALPN: &[u8] = b"\x00\x09\x08http/1.1";

// RFC 8446 §4.1.3 reserves this random for HelloRetryRequest. Never treat
// it as an ordinary ServerHello, even if the extension layout looks valid.
const RETRY: [u8; 32] = [
    0xcf, 0x21, 0xad, 0x74, 0xe5, 0x9a, 0x61, 0x11, 0xbe, 0x1d, 0x8c, 0x02, 0x1e, 0x65, 0xb8, 0x91,
    0xc2, 0xa2, 0x11, 0x16, 0x7a, 0xbb, 0x8c, 0x5e, 0x07, 0x9e, 0x09, 0xe2, 0xc8, 0xa8, 0x33, 0x9c,
];

pub fn client(name: &str) -> Result<(agreement::EphemeralPrivateKey, Vec<u8>)> {
    let rng = SystemRandom::new();
    let private = agreement::EphemeralPrivateKey::generate(&agreement::ECDH_P256, &rng)?;
    let public = private.compute_public_key()?;
    let mut random = [0; 32];
    rng.fill(&mut random)?;

    let mut extensions = Vec::new();
    let mut add = |kind: u16, data: &[u8]| -> Result<()> {
        extensions.extend(kind.to_be_bytes());
        extensions.extend(vector(data)?);
        Ok(())
    };
    let sni = [&[0][..], &vector(name.as_bytes())?].concat();
    add(0, &vector(&sni)?)?;
    add(43, &[2, 3, 4])?;
    add(10, &vector(&P256.to_be_bytes())?)?;
    let share = [&P256.to_be_bytes()[..], &vector(public.as_ref())?].concat();
    add(51, &vector(&share)?)?;
    let signatures = crate::certificate::SCHEMES.map(u16::to_be_bytes);
    add(13, &vector(signatures.as_flattened())?)?;
    add(16, ALPN)?;
    // RFC 8446 §4.2.9 requires a mode for ticket issuance. No PSK or
    // early_data extension is offered, so every handshake stays fresh.
    add(45, &[1, 1])?;

    let mut body = vec![3, 3];
    body.extend(random);
    // Empty session ID, one AES-128-GCM suite, null compression.
    body.extend([0, 0, 2, 0x13, 1, 1, 0]);
    body.extend(vector(&extensions)?);
    Ok((private, message(1, &body)?))
}

pub fn server(bytes: &[u8]) -> Result<&[u8]> {
    let mut body = Reader(bytes);
    if body.short()? != 0x0303 || body.take(32)? == RETRY || body.take(4)? != [0, 0x13, 1, 0] {
        return Err(Error::Negotiation);
    }
    let mut extensions = Reader(body.vector()?);
    body.finish()?;
    let mut version = false;
    let mut key = None;
    while !extensions.0.is_empty() {
        let kind = extensions.short()?;
        let value = extensions.vector()?;
        match kind {
            43 if !version && value == [3, 4] => version = true,
            51 if key.is_none() => {
                let mut share = Reader(value);
                if share.short()? != P256 {
                    return Err(Error::Negotiation);
                }
                // ring validates the point when consuming the ephemeral key.
                key = Some(share.vector()?);
                share.finish()?;
            }
            _ => return Err(Error::Negotiation),
        }
    }
    key.filter(|_| version).ok_or(Error::Negotiation)
}

pub fn encrypted(bytes: &[u8]) -> Result<()> {
    let mut body = Reader(bytes);
    let mut extensions = Reader(body.vector()?);
    body.finish()?;
    let (mut sni, mut alpn, mut groups) = (false, false, false);
    while !extensions.0.is_empty() {
        let kind = extensions.short()?;
        let value = extensions.vector()?;
        match kind {
            0 if !sni && value.is_empty() => sni = true,
            16 if !alpn && value == ALPN => alpn = true,
            10 if !groups => {
                let mut list = Reader(value);
                let offered = list.vector()?;
                list.finish()?;
                if offered.is_empty() || offered.len() % 2 != 0 {
                    return Err(Error::Negotiation);
                }
                groups = true;
            }
            _ => return Err(Error::Negotiation),
        }
    }
    alpn.then_some(()).ok_or(Error::Negotiation)
}

#[test]
fn only_one_offered_application_protocol_is_accepted() {
    let protocol = [&[0, 16][..], &vector(ALPN).unwrap()].concat();
    assert!(encrypted(&vector(&protocol).unwrap()).is_ok());
    assert_eq!(
        encrypted(&vector(&protocol.repeat(2)).unwrap()),
        Err(Error::Negotiation)
    );
    let mut unknown = protocol.clone();
    unknown.extend([255, 255, 0, 0]);
    assert_eq!(
        encrypted(&vector(&unknown).unwrap()),
        Err(Error::Negotiation)
    );
    let mut other = protocol;
    *other.last_mut().unwrap() = b'0';
    assert_eq!(encrypted(&vector(&other).unwrap()), Err(Error::Negotiation));
}

#[test]
fn ticket_mode_never_offers_a_psk_or_early_data() {
    let (_, hello) = client("fixture.test").unwrap();
    let mut body = Reader(&hello[4..]);
    // Skip legacy version, random, empty session ID, suite and compression.
    body.take(34).unwrap();
    assert_eq!(body.take(7).unwrap(), [0, 0, 2, 0x13, 1, 1, 0]);
    let mut extensions = Reader(body.vector().unwrap());
    body.finish().unwrap();
    let mut modes = Vec::new();
    while !extensions.0.is_empty() {
        let kind = extensions.short().unwrap();
        let value = extensions.vector().unwrap();
        match kind {
            41 | 42 => panic!("unexpected resumption or early data"),
            45 => modes.push(value),
            _ => {}
        }
    }
    assert_eq!(modes, [&[1, 1]]);
}
