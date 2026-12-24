#![doc = include_str!("README.md")]

use crate::{Error, Result};
use hmac::{EagerHash, Hmac, KeyInit, Mac};
use md5::Md5;
use sha2::{Digest, Sha256, Sha384, Sha512};

/// MD5 is only for matching legacy checksums.
#[derive(Clone, Copy, Debug)]
pub enum Hash {
    Md5,
    Sha256,
    Sha384,
    Sha512,
}

impl Hash {
    /// Raw bytes, suitable for hex or Base64 encoding.
    pub fn digest(self, input: &[u8]) -> Vec<u8> {
        match self {
            Self::Md5 => Md5::digest(input).to_vec(),
            Self::Sha256 => Sha256::digest(input).to_vec(),
            Self::Sha384 => Sha384::digest(input).to_vec(),
            Self::Sha512 => Sha512::digest(input).to_vec(),
        }
    }

    pub fn hex(self, input: &[u8]) -> String {
        hex::encode(self.digest(input))
    }
}

/// Supported message authentication algorithms. Keys are raw bytes.
#[derive(Clone, Copy, Debug)]
pub enum HmacSha {
    Sha256,
    Sha384,
    Sha512,
}

fn keyed<D: EagerHash>(key: &[u8], body: &[u8]) -> Result<Hmac<D>> {
    if key.is_empty() {
        return Err(Error::invalid("HMAC needs a non-empty shared secret"));
    }
    let mut mac = Hmac::<D>::new_from_slice(key).map_err(|_| Error::Crypto("invalid HMAC key"))?;
    mac.update(body);
    Ok(mac)
}

impl HmacSha {
    pub fn sign(self, key: &[u8], body: &[u8]) -> Result<Vec<u8>> {
        Ok(match self {
            Self::Sha256 => keyed::<Sha256>(key, body)?.finalize().into_bytes().to_vec(),
            Self::Sha384 => keyed::<Sha384>(key, body)?.finalize().into_bytes().to_vec(),
            Self::Sha512 => keyed::<Sha512>(key, body)?.finalize().into_bytes().to_vec(),
        })
    }

    /// Verify the full tag using RustCrypto's MAC verification primitive.
    pub fn verify(self, key: &[u8], body: &[u8], tag: &[u8]) -> Result<()> {
        match self {
            Self::Sha256 => keyed::<Sha256>(key, body)?.verify_slice(tag),
            Self::Sha384 => keyed::<Sha384>(key, body)?.verify_slice(tag),
            Self::Sha512 => keyed::<Sha512>(key, body)?.verify_slice(tag),
        }
        .map_err(|_| Error::Crypto("HMAC authentication failed"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc_4231_case_one() {
        let key = [0x0b; 20];
        for (algo, expected) in [
            (
                HmacSha::Sha256,
                "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7",
            ),
            (
                HmacSha::Sha384,
                "afd03944d84895626b0825f4ab46907f15f9dadbe4101ec682aa034c7cebc59cfaea9ea9076ede7f4af152e8b2fa9cb6",
            ),
            (
                HmacSha::Sha512,
                "87aa7cdea5ef619d4ff0b4241a1d6cb02379f4e2ce4ec2787ad0b30545e17cde\
                               daa833b7d6b8a702038b274eaea3f4e4be9d914eeb61f1702e696c203a126854",
            ),
        ] {
            let tag = algo.sign(&key, b"Hi There").unwrap();
            assert_eq!(hex::encode(&tag), expected);
            algo.verify(&key, b"Hi There", &tag).unwrap();
            assert!(algo.verify(&key, b"Hi There", &tag[1..]).is_err());
            assert!(algo.verify(b"", b"Hi There", &tag).is_err());
        }
    }

    #[test]
    fn checksum_vectors() {
        assert_eq!(Hash::Md5.hex(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(
            Hash::Sha256.hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(Hash::Sha384.digest(b"abc").len(), 48);
        assert_eq!(Hash::Sha512.digest(b"abc").len(), 64);
    }
}
