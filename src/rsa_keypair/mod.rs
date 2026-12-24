#![doc = include_str!("README.md")]

use crate::{Error, Result};
use getrandom::SysRng;
use rsa::pkcs8::{
    DecodePrivateKey, DecodePublicKey, EncodePrivateKey, EncodePublicKey, LineEnding,
};
use rsa::{PrivateKey, PublicKey};
use sha2::Sha256;
use zeroize::Zeroizing;

/// A private key has no Debug or Display implementation in this API.
pub struct Private(PrivateKey);
pub struct Public(PublicKey);

/// Uses the system random source. The default public exponent is 65537.
pub fn generate(bits: usize) -> Result<Private> {
    if !matches!(bits, 2048 | 3072 | 4096) {
        return Err(Error::invalid("choose 2048, 3072 or 4096 bits"));
    }
    PrivateKey::new(&mut SysRng, bits)
        .map(Private)
        .map_err(|_| Error::Crypto("RSA generation failed"))
}

impl Private {
    pub fn public(&self) -> Public {
        Public(self.0.to_public_key())
    }

    pub fn from_pkcs8(pem: &str) -> Result<Self> {
        PrivateKey::from_pkcs8_pem(pem)
            .map(Self)
            .map_err(|_| Error::Crypto("expected a PKCS#8 RSA private key"))
    }

    /// Unencrypted PEM. The returned buffer is wiped on drop.
    pub fn pkcs8(&self) -> Result<Zeroizing<String>> {
        self.0
            .to_pkcs8_pem(LineEnding::LF)
            .map_err(|_| Error::Crypto("PKCS#8 export failed"))
    }

    /// OAEP with SHA-256 for the message and the mask, and an empty label.
    pub fn decrypt(&self, ciphertext: &[u8]) -> Result<Vec<u8>> {
        self.0
            .oaep_decrypt::<Sha256>(ciphertext)
            .map_err(|_| Error::Crypto("RSA decryption failed"))
    }

    /// RSA-PSS over the message with SHA-256 and a 32-byte salt.
    pub fn sign(&self, message: &[u8]) -> Result<Vec<u8>> {
        self.0
            .pss_sign::<Sha256>(message)
            .map_err(|_| Error::Crypto("RSA signing failed"))
    }
}

impl Public {
    pub fn from_spki(pem: &str) -> Result<Self> {
        PublicKey::from_public_key_pem(pem)
            .map(Self)
            .map_err(|_| Error::Crypto("expected an SPKI RSA public key"))
    }

    pub fn spki(&self) -> Result<String> {
        self.0
            .to_public_key_pem(LineEnding::LF)
            .map_err(|_| Error::Crypto("SPKI export failed"))
    }

    pub fn encrypt(&self, message: &[u8]) -> Result<Vec<u8>> {
        self.0
            .oaep_encrypt::<Sha256>(message)
            .map_err(|_| Error::Crypto("RSA encryption failed, check message length"))
    }

    pub fn verify(&self, message: &[u8], signature: &[u8]) -> Result<()> {
        self.0
            .pss_verify::<Sha256>(message, signature)
            .map_err(|_| Error::Crypto("invalid RSA signature"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pem_round_trip_and_oaep_limit() {
        assert!(generate(1024).is_err());
        assert!(Private::from_pkcs8("not a key").is_err());
        let original = generate(2048).unwrap();
        let key = Private::from_pkcs8(&original.pkcs8().unwrap()).unwrap();
        let public = Public::from_spki(&original.public().spki().unwrap()).unwrap();
        let mut encrypted = public.encrypt(&[42; 190]).unwrap();
        assert!(public.encrypt(&[42; 191]).is_err());
        assert_eq!(key.decrypt(&encrypted).unwrap(), [42; 190]);
        encrypted[0] ^= 1;
        assert!(key.decrypt(&encrypted).is_err());
    }
}
