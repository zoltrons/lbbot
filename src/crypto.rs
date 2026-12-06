//! Everything derived from `TOKEN_KEY`: encrypted LB tokens and keyed hashes of Discord ids.
//!
//! Each use gets its own subkey from BLAKE3's key derivation, so one key never serves two purposes.

use anyhow::{Context, Result, anyhow, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use chacha20poly1305::{
    Key, XChaCha20Poly1305, XNonce,
    aead::{Aead, Generate, KeyInit, Payload},
};
use zeroize::Zeroizing;

/// First byte of a stored token in the current format: version || 24-byte nonce || ciphertext + tag.
const TOKEN_V2: u8 = 2;

pub struct Crypto {
    tokens: XChaCha20Poly1305,
    ids: Zeroizing<[u8; 32]>,
}

impl Crypto {
    /// `TOKEN_KEY`: 32 bytes, base64 encoded (`openssl rand -base64 32`).
    pub fn from_base64(key: &str) -> Result<Self> {
        let bytes = Zeroizing::new(STANDARD.decode(key.trim()).context("TOKEN_KEY is not base64")?);
        let raw = Zeroizing::new(<[u8; 32]>::try_from(bytes.as_slice()).ok().context("TOKEN_KEY must be 32 bytes")?);
        let tokens = Zeroizing::new(blake3::derive_key("lbbot 2026 listenbrainz token encryption", raw.as_slice()));
        Ok(Self {
            tokens: XChaCha20Poly1305::new(&Key::from(*tokens)),
            ids: Zeroizing::new(blake3::derive_key("lbbot 2026 discord id hash", raw.as_slice())),
        })
    }

    /// Keyed hash of a Discord user or server id. The database stores only this, so a leaked database
    /// doesn't show which Discord account belongs to which ListenBrainz account.
    pub fn id(&self, discord_id: i64) -> i64 {
        let hash = blake3::keyed_hash(&self.ids, &discord_id.to_le_bytes());
        i64::from_le_bytes(hash.as_bytes()[..8].try_into().expect("8 bytes"))
    }

    /// Identifies `TOKEN_KEY` without revealing it, so a wrong key is caught before it hashes anything.
    pub fn key_check(&self) -> String {
        format!("{:016x}", self.id(0))
    }

    /// Short form of `id` for logs.
    pub fn log_id(&self, discord_id: i64) -> String {
        format!("{:08x}", self.id(discord_id) as u32)
    }

    /// `owner` (the user's hashed Discord id) is authenticated with the token, so a token copied to
    /// another user's row fails to decrypt.
    pub fn encrypt(&self, plain: &str, owner: i64) -> Vec<u8> {
        let nonce = XNonce::generate();
        let payload = Payload { msg: plain.as_bytes(), aad: &owner.to_le_bytes() };
        let mut out = vec![TOKEN_V2];
        out.extend_from_slice(&nonce);
        out.extend(self.tokens.encrypt(&nonce, payload).expect("encrypting into Vec cannot fail"));
        out
    }

    pub fn decrypt(&self, data: &[u8], owner: i64) -> Result<String> {
        ensure!(data.len() >= 1 + 24 + 16 && data[0] == TOKEN_V2, "stored token has an unknown format");
        let (nonce, ct) = data[1..].split_at(24);
        let nonce = XNonce::try_from(nonce).context("bad nonce")?;
        let plain = self
            .tokens
            .decrypt(&nonce, Payload { msg: ct, aad: &owner.to_le_bytes() })
            .map_err(|_| anyhow!("token decryption failed"))?;
        Ok(String::from_utf8(plain)?)
    }
}

#[cfg(test)]
pub fn test_crypto() -> Crypto {
    Crypto::from_base64("AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=").unwrap()
}

#[cfg(test)]
mod tests {
    #[test]
    fn tokens_roundtrip_and_are_bound_to_their_owner() {
        let c = super::test_crypto();
        let enc = c.encrypt("secret-token", 42);
        assert_eq!(c.decrypt(&enc, 42).unwrap(), "secret-token");
        assert!(c.decrypt(&enc, 43).is_err(), "a token copied to another user must not decrypt");
        assert_ne!(c.encrypt("secret-token", 42), enc);

        let empty = c.encrypt("", 42);
        assert_eq!(c.decrypt(&empty, 42).unwrap(), "");

        let mut wrong_version = enc.clone();
        wrong_version[0] = 99;
        assert!(c.decrypt(&wrong_version, 42).is_err());
        let mut tampered = enc.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 1;
        assert!(c.decrypt(&tampered, 42).is_err());
        assert!(c.decrypt(&enc[..enc.len() - 1], 42).is_err());
        assert!(c.decrypt(&[], 42).is_err());
    }

    #[test]
    fn key_validation_rejects_bad_base64_and_length() {
        assert!(super::Crypto::from_base64("not base64!").is_err());
        assert!(super::Crypto::from_base64("AAECAw==").is_err());
    }

    #[test]
    fn ids_are_stable_keyed_and_distinct() {
        let c = super::test_crypto();
        let other = super::Crypto::from_base64("HxwdHh8AAQIDBAUGBwgJCgsMDQ4PEBESExQVFhcYGRo=").unwrap();
        let id = 1_575_552_236_925_493_248;
        assert_eq!(c.id(id), c.id(id));
        assert_ne!(c.id(id), id);
        assert_ne!(c.id(id), c.id(id + 1));
        assert_ne!(c.id(id), other.id(id), "the hash depends on TOKEN_KEY");
    }

    proptest::proptest! {
        #[test]
        fn prop_encrypt_decrypt_owner_bound_and_tamper_evident(
            plain in ".*",
            owner1 in proptest::prelude::any::<i64>(),
            owner2 in proptest::prelude::any::<i64>(),
            bit in 0usize..512,
        ) {
            let c = super::test_crypto();
            let enc = c.encrypt(&plain, owner1);
            proptest::prop_assert_eq!(c.decrypt(&enc, owner1).unwrap(), plain);
            if owner1 != owner2 {
                proptest::prop_assert!(c.decrypt(&enc, owner2).is_err());
            }
            let mut flipped = enc.clone();
            let idx = (bit / 8) % flipped.len();
            flipped[idx] ^= 1 << (bit % 8);
            proptest::prop_assert!(c.decrypt(&flipped, owner1).is_err());
        }
    }
}
