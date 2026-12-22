use crate::{Error, Result, record::Traffic};
use ring::{aead, agreement, digest, hkdf, hmac};

const HASH: hkdf::Algorithm = hkdf::HKDF_SHA256;
const ZERO: [u8; 32] = [0; 32];

/// RFC 8446 §7.1. All labels are protocol constants, and the context is
/// either empty or a SHA-256 transcript hash. ring performs every expansion.
fn label(len: u16, name: &[u8], context: &[u8]) -> Vec<u8> {
    let mut info = len.to_be_bytes().to_vec();
    info.push((6 + name.len()) as u8);
    info.extend(b"tls13 ");
    info.extend(name);
    info.push(context.len() as u8);
    info.extend(context);
    info
}

fn extract(previous: &hkdf::Prk, input: &[u8]) -> Result<hkdf::Prk> {
    let empty = digest::digest(&digest::SHA256, &[]);
    let info = label(32, b"derived", empty.as_ref());
    let salt = hkdf::Salt::from(previous.expand(&[&info], HASH)?);
    Ok(salt.extract(input))
}

pub struct Secret(hkdf::Prk);

impl Secret {
    pub fn handshake(private: agreement::EphemeralPrivateKey, peer: &[u8]) -> Result<Self> {
        // Without PSK the schedule still includes the zero-input early secret.
        let early = hkdf::Salt::new(HASH, &ZERO).extract(&ZERO);
        let key = agreement::UnparsedPublicKey::new(&agreement::ECDH_P256, peer);
        agreement::agree_ephemeral(private, &key, |shared| extract(&early, shared).map(Self))?
    }

    pub fn master(&self) -> Result<Self> {
        extract(&self.0, &ZERO).map(Self)
    }

    pub fn derive(&self, name: &[u8], hash: &digest::Digest) -> Result<Self> {
        let info = label(32, name, hash.as_ref());
        Ok(Self(self.0.expand(&[&info], HASH)?.into()))
    }

    fn finished_key(&self) -> Result<hmac::Key> {
        let info = label(32, b"finished", &[]);
        Ok(self.0.expand(&[&info], hmac::HMAC_SHA256)?.into())
    }

    pub fn verify(&self, hash: &digest::Digest, received: &[u8]) -> Result<()> {
        hmac::verify(&self.finished_key()?, hash.as_ref(), received).map_err(|_| Error::Finished)
    }

    pub fn sign(&self, hash: &digest::Digest) -> Result<hmac::Tag> {
        Ok(hmac::sign(&self.finished_key()?, hash.as_ref()))
    }

    pub fn traffic(&self) -> Result<Traffic> {
        struct Iv;
        impl hkdf::KeyType for Iv {
            fn len(&self) -> usize {
                aead::NONCE_LEN
            }
        }

        let key_info = label(16, b"key", &[]);
        let key = self.0.expand(&[&key_info], &aead::AES_128_GCM)?.into();
        let mut iv = [0; aead::NONCE_LEN];
        self.0
            .expand(&[&label(12, b"iv", &[])], Iv)?
            .fill(&mut iv)?;
        Ok(Traffic::new(key, iv))
    }
}

#[test]
fn finished_requires_the_exact_transcript_and_full_tag() {
    // Fixed, test-only input isolates the Finished check from record authentication.
    let secret = Secret(hkdf::Salt::new(HASH, &ZERO).extract(b"fixture"));
    let hash = digest::digest(&digest::SHA256, b"transcript");
    let tag = secret.sign(&hash).unwrap();
    secret.verify(&hash, tag.as_ref()).unwrap();
    let other = digest::digest(&digest::SHA256, b"other");
    assert_eq!(secret.verify(&other, tag.as_ref()), Err(Error::Finished));
    assert_eq!(
        secret.verify(&hash, &tag.as_ref()[..31]),
        Err(Error::Finished)
    );
}
