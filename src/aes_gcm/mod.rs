#![doc = include_str!("README.md")]

use crate::base64::Alphabet::Standard;
use crate::{Error, Result};
use ::aes_gcm::{
    Aes256Gcm, KeyInit,
    aead::{Aead, Payload},
};
use pbkdf2::pbkdf2_hmac;
use sha2::Sha256;
use zeroize::Zeroizing;

const PREFIX: &str = "gm1.";
const SALT: usize = 16;
const NONCE: usize = 12;
const TAG: usize = 16;
const ROUNDS: u32 = 600_000;

fn cipher(passphrase: &[u8], salt: &[u8]) -> Result<Aes256Gcm> {
    if passphrase.is_empty() {
        return Err(Error::invalid("passphrase is required"));
    }
    let mut key = Zeroizing::new([0u8; 32]);
    pbkdf2_hmac::<Sha256>(passphrase, salt, ROUNDS, key.as_mut());
    Ok(Aes256Gcm::new((&*key).into()))
}

/// Bind ciphertext to a context such as a tenant and record ID.
/// The caller must supply the same context to open the record.
pub fn seal(passphrase: &[u8], plaintext: &[u8], context: &[u8]) -> Result<String> {
    let mut envelope = vec![0u8; SALT + NONCE];
    getrandom::fill(&mut envelope).map_err(|_| Error::Crypto("randomness unavailable"))?;
    let (salt, nonce) = envelope.split_at(SALT);
    let nonce: &[u8; NONCE] = nonce.try_into().expect("fixed header");
    let ciphertext = cipher(passphrase, salt)?
        .encrypt(
            nonce.into(),
            Payload {
                msg: plaintext,
                aad: context,
            },
        )
        .map_err(|_| Error::Crypto("AES-GCM encryption failed"))?;
    envelope.extend_from_slice(&ciphertext);
    Ok(format!("{PREFIX}{}", Standard.encode(envelope)))
}

/// Reject unknown versions and truncated records before deriving a key.
pub fn open(passphrase: &[u8], encoded: &str, context: &[u8]) -> Result<Vec<u8>> {
    let data = encoded
        .strip_prefix(PREFIX)
        .ok_or_else(|| Error::invalid("expected a gm1 envelope"))?;
    let envelope = Standard.decode(data)?;
    if envelope.len() < SALT + NONCE + TAG {
        return Err(Error::invalid("incomplete gm1 envelope"));
    }
    let (salt, rest) = envelope.split_at(SALT);
    let (nonce, ciphertext) = rest.split_at(NONCE);
    let nonce: &[u8; NONCE] = nonce.try_into().expect("checked header");
    cipher(passphrase, salt)?
        .decrypt(
            nonce.into(),
            Payload {
                msg: ciphertext,
                aad: context,
            },
        )
        .map_err(|_| Error::Crypto("AES-GCM authentication failed"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_length_and_password() {
        assert!(open(b"password", "gm2.AAAA", b"").is_err());
        assert!(open(b"password", "gm1.AAAA", b"").is_err());
        assert!(seal(b"", b"hello", b"").is_err());
    }

    #[test]
    fn fresh_envelope_and_modified_data() {
        let first = seal(b"fixture passphrase", b"", b"").unwrap();
        let second = seal(b"fixture passphrase", b"", b"").unwrap();
        assert_ne!(first, second);
        assert_eq!(open(b"fixture passphrase", &first, b"").unwrap(), b"");
        let mut raw = Standard
            .decode(first.strip_prefix(PREFIX).unwrap())
            .unwrap();
        *raw.last_mut().unwrap() ^= 1;
        let altered = format!("{PREFIX}{}", Standard.encode(raw));
        assert!(open(b"fixture passphrase", &altered, b"").is_err());
        assert!(open(b"wrong passphrase", &first, b"").is_err());
    }
}
