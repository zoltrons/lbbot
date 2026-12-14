//! Everything derived from `TOKEN_KEY` (and optional separate `TOKEN_ENC_KEY`):
//! encrypted LB tokens (`TOKEN_V3`, with legacy `TOKEN_V2` read compatibility) and keyed hashes of Discord ids.
//!
//! Each use gets its own subkey from BLAKE3's key derivation, so one key never serves two purposes.
//! `TOKEN_V3` binds each ciphertext's per-token key to the caller's raw Discord id (which is never stored
//! in PostgreSQL) plus a random 32-byte salt, and authenticates the hashed owner id and ListenBrainz username.

use anyhow::{Context, Result, anyhow, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use chacha20poly1305::{
    Key, XChaCha20Poly1305, XNonce,
    aead::{Aead, Generate, KeyInit, Payload},
};
use zeroize::Zeroizing;

/// Legacy format: version(2) || 24-byte nonce || ciphertext + tag.
const TOKEN_V2: u8 = 2;
/// Hardened format: version(3) || 32-byte salt || 24-byte nonce || ciphertext + tag.
/// Per-token key derives from `tokens_v3_root`, the raw `discord_id` (never stored in DB), and `salt`.
const TOKEN_V3: u8 = 3;

pub struct Crypto {
    tokens_v2: XChaCha20Poly1305,
    tokens_v3_root: Zeroizing<[u8; 32]>,
    has_enc_key: bool,
    ids: Zeroizing<[u8; 32]>,
}

impl Crypto {
    /// `TOKEN_KEY`: 32 bytes, base64 encoded (`openssl rand -base64 32`).
    #[cfg(test)]
    pub fn from_base64(key: &str) -> Result<Self> {
        Self::from_base64_with_enc_key(key, None)
    }

    /// Same as `from_base64`, optionally combining an independent `TOKEN_ENC_KEY` (also 32-byte base64)
    /// into the `TOKEN_V3` root key so leaking `TOKEN_KEY` + DB alone cannot derive token encryption keys.
    pub fn from_base64_with_enc_key(key: &str, enc_key: Option<&str>) -> Result<Self> {
        let decode32 = |val: &str, name: &str| -> Result<Zeroizing<[u8; 32]>> {
            let bytes = Zeroizing::new(STANDARD.decode(val.trim()).with_context(|| format!("{name} is not base64"))?);
            Ok(Zeroizing::new(<[u8; 32]>::try_from(bytes.as_slice()).ok().with_context(|| format!("{name} must be 32 bytes"))?))
        };
        let raw = decode32(key, "TOKEN_KEY")?;
        let tokens_v2_key = Zeroizing::new(blake3::derive_key("lbbot 2026 listenbrainz token encryption", raw.as_slice()));
        let (tokens_v3_root, has_enc_key) = match enc_key.map(str::trim).filter(|s| !s.is_empty()) {
            Some(extra) => {
                let enc = decode32(extra, "TOKEN_ENC_KEY")?;
                let mut combined = Zeroizing::new([0u8; 64]);
                combined[..32].copy_from_slice(raw.as_slice());
                combined[32..].copy_from_slice(enc.as_slice());
                (Zeroizing::new(blake3::derive_key("lbbot 2026 listenbrainz token v3 split", combined.as_slice())), true)
            }
            None => (Zeroizing::new(blake3::derive_key("lbbot 2026 listenbrainz token v3", raw.as_slice())), false),
        };
        Ok(Self {
            tokens_v2: XChaCha20Poly1305::new(&Key::from(*tokens_v2_key)),
            tokens_v3_root,
            has_enc_key,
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

    /// Whether a separate `TOKEN_ENC_KEY` was configured.
    pub fn has_enc_key(&self) -> bool {
        self.has_enc_key
    }

    /// Identifies the active `TOKEN_V3` root key (including `TOKEN_ENC_KEY` when set) without revealing it.
    pub fn enc_key_check(&self) -> String {
        let hash = blake3::keyed_hash(&self.tokens_v3_root, b"lbbot-token-v3-check");
        let n = u64::from_le_bytes(hash.as_bytes()[..8].try_into().expect("8 bytes"));
        format!("{n:016x}")
    }

    /// Short form of `id` for logs.
    pub fn log_id(&self, discord_id: i64) -> String {
        format!("{:08x}", self.id(discord_id) as u32)
    }

    fn v3_cipher(&self, discord_id: i64, salt: &[u8; 32]) -> XChaCha20Poly1305 {
        let mut h = blake3::Hasher::new_keyed(&self.tokens_v3_root);
        h.update(b"lbbot-token-v3:");
        h.update(&discord_id.to_le_bytes());
        h.update(salt);
        let key = Zeroizing::new(*h.finalize().as_bytes());
        XChaCha20Poly1305::new(&Key::from(*key))
    }

    fn v3_aad(owner: i64, lb_name: &str, salt: &[u8; 32]) -> Vec<u8> {
        let lower = lb_name.to_ascii_lowercase();
        let mut aad = Vec::with_capacity(1 + 8 + 32 + lower.len());
        aad.push(TOKEN_V3);
        aad.extend_from_slice(&owner.to_le_bytes());
        aad.extend_from_slice(salt);
        aad.extend_from_slice(lower.as_bytes());
        aad
    }

    /// Encrypts a user's ListenBrainz token (`TOKEN_V3`): unique per-token key derived from the live raw
    /// `discord_id` (never stored in Postgres) + 32-byte CSPRNG salt, with AAD binding owner hash and LB username.
    pub fn encrypt_for_user(&self, plain: &str, discord_id: i64, owner: i64, lb_name: &str) -> Vec<u8> {
        let n1 = XNonce::generate();
        let n2 = XNonce::generate();
        let mut salt = [0u8; 32];
        salt[..24].copy_from_slice(&n1);
        salt[24..].copy_from_slice(&n2[..8]);
        let nonce = XNonce::generate();
        let aad = Self::v3_aad(owner, lb_name, &salt);
        let cipher = self.v3_cipher(discord_id, &salt);
        let mut out = Vec::with_capacity(1 + 32 + 24 + plain.len() + 16);
        out.push(TOKEN_V3);
        out.extend_from_slice(&salt);
        out.extend_from_slice(&nonce);
        out.extend(cipher.encrypt(&nonce, Payload { msg: plain.as_bytes(), aad: &aad }).expect("encrypting into Vec cannot fail"));
        out
    }

    /// Decrypts a `TOKEN_V3` or legacy `TOKEN_V2` blob into a `Zeroizing<String>` that wipes RAM on drop.
    /// `TOKEN_V3` requires the live raw `discord_id` and fails closed when absent.
    pub fn decrypt_for_user(&self, data: &[u8], discord_id: Option<i64>, owner: i64, lb_name: &str) -> Result<Zeroizing<String>> {
        ensure!(!data.is_empty(), "stored token is empty");
        match data[0] {
            TOKEN_V3 => {
                ensure!(data.len() >= 1 + 32 + 24 + 16, "stored token v3 has an invalid length");
                let discord_id = discord_id.ok_or_else(|| anyhow!("raw Discord id required to decrypt v3 token"))?;
                let salt: [u8; 32] = data[1..33].try_into().expect("32 bytes");
                let nonce = XNonce::try_from(&data[33..57]).context("bad nonce")?;
                let ct = &data[57..];
                let aad = Self::v3_aad(owner, lb_name, &salt);
                let cipher = self.v3_cipher(discord_id, &salt);
                let plain = Zeroizing::new(
                    cipher
                        .decrypt(&nonce, Payload { msg: ct, aad: &aad })
                        .map_err(|_| anyhow!("token decryption failed"))?,
                );
                Ok(Zeroizing::new(String::from_utf8(plain.to_vec())?))
            }
            TOKEN_V2 => {
                ensure!(data.len() >= 1 + 24 + 16, "stored token v2 has an invalid length");
                let (nonce, ct) = data[1..].split_at(24);
                let nonce = XNonce::try_from(nonce).context("bad nonce")?;
                let plain = Zeroizing::new(
                    self.tokens_v2
                        .decrypt(&nonce, Payload { msg: ct, aad: &owner.to_le_bytes() })
                        .map_err(|_| anyhow!("token decryption failed"))?,
                );
                Ok(Zeroizing::new(String::from_utf8(plain.to_vec())?))
            }
            _ => anyhow::bail!("stored token has an unknown format"),
        }
    }

    /// True if a stored token blob is in the legacy `TOKEN_V2` format (decryptable without a live `discord_id`).
    pub fn is_legacy_v2(data: &[u8]) -> bool {
        data.first() == Some(&TOKEN_V2)
    }

    #[cfg(test)]
    pub fn encrypt_v2(&self, plain: &str, owner: i64) -> Vec<u8> {
        let nonce = XNonce::generate();
        let payload = Payload { msg: plain.as_bytes(), aad: &owner.to_le_bytes() };
        let mut out = vec![TOKEN_V2];
        out.extend_from_slice(&nonce);
        out.extend(self.tokens_v2.encrypt(&nonce, payload).expect("encrypting into Vec cannot fail"));
        out
    }
}

#[cfg(test)]
pub fn test_crypto() -> Crypto {
    Crypto::from_base64("AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=").unwrap()
}

#[cfg(test)]
mod tests {
    #[test]
    fn v3_tokens_bind_discord_id_owner_and_lb_name_and_preserve_v2_compat() {
        let c = super::test_crypto();
        let hash = c.id(999);
        let enc = c.encrypt_for_user("secret-token", 999, hash, "Alice");
        assert_eq!(c.decrypt_for_user(&enc, Some(999), hash, "alice").unwrap().as_str(), "secret-token");
        assert!(c.decrypt_for_user(&enc, None, hash, "Alice").is_err(), "v3 must fail without raw discord_id");
        assert!(c.decrypt_for_user(&enc, Some(1000), hash, "Alice").is_err(), "wrong raw discord_id must fail");
        assert!(c.decrypt_for_user(&enc, Some(999), hash + 1, "Alice").is_err(), "copied to another owner must fail");
        assert!(c.decrypt_for_user(&enc, Some(999), hash, "Bob").is_err(), "copied to another LB name must fail");
        assert_ne!(c.encrypt_for_user("secret-token", 999, hash, "Alice"), enc);

        // Separate TOKEN_ENC_KEY isolates v3 keys from TOKEN_KEY alone while preserving id hashes.
        let split = super::Crypto::from_base64_with_enc_key(
            "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=",
            Some("HxwdHh8AAQIDBAUGBwgJCgsMDQ4PEBESExQVFhcYGRo="),
        ).unwrap();
        assert_eq!(split.id(999), c.id(999), "discord_hash stays identical when TOKEN_ENC_KEY is added");
        let split_enc = split.encrypt_for_user("secret-token", 999, hash, "Alice");
        assert_eq!(split.decrypt_for_user(&split_enc, Some(999), hash, "Alice").unwrap().as_str(), "secret-token");
        assert!(c.decrypt_for_user(&split_enc, Some(999), hash, "Alice").is_err(), "TOKEN_KEY alone cannot decrypt split-key token");

        // Legacy v2 tokens still decrypt cleanly.
        let legacy = c.encrypt_v2("old-token", hash);
        assert!(super::Crypto::is_legacy_v2(&legacy));
        assert_eq!(c.decrypt_for_user(&legacy, None, hash, "Alice").unwrap().as_str(), "old-token");

        let mut wrong_version = enc.clone();
        wrong_version[0] = 99;
        assert!(c.decrypt_for_user(&wrong_version, Some(999), hash, "Alice").is_err());
        let mut tampered = enc.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 1;
        assert!(c.decrypt_for_user(&tampered, Some(999), hash, "Alice").is_err());
        assert!(c.decrypt_for_user(&enc[..enc.len() - 1], Some(999), hash, "Alice").is_err());
        assert!(c.decrypt_for_user(&[], Some(999), hash, "Alice").is_err());
    }

    #[test]
    fn key_validation_rejects_bad_base64_and_length() {
        assert!(super::Crypto::from_base64("not base64!").is_err());
        assert!(super::Crypto::from_base64("AAECAw==").is_err());
        assert!(super::Crypto::from_base64_with_enc_key("AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=", Some("bad!")).is_err());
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
        let with_enc = super::Crypto::from_base64_with_enc_key(
            "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=",
            Some("HxwdHh8AAQIDBAUGBwgJCgsMDQ4PEBESExQVFhcYGRo="),
        ).unwrap();
        assert!(!c.has_enc_key());
        assert!(with_enc.has_enc_key());
        assert_eq!(c.key_check(), with_enc.key_check(), "TOKEN_ENC_KEY does not change Discord ID hashes");
        assert_ne!(c.enc_key_check(), with_enc.enc_key_check(), "enc_key_check detects missing or changed TOKEN_ENC_KEY");
    }

    proptest::proptest! {
        #[test]
        fn prop_encrypt_decrypt_owner_bound_and_tamper_evident(
            plain in ".*",
            discord1 in proptest::prelude::any::<i64>(),
            discord2 in proptest::prelude::any::<i64>(),
            bit in 0usize..512,
        ) {
            let c = super::test_crypto();
            let owner1 = c.id(discord1);
            let enc = c.encrypt_for_user(&plain, discord1, owner1, "user");
            let dec = c.decrypt_for_user(&enc, Some(discord1), owner1, "user").unwrap();
            proptest::prop_assert_eq!(dec.as_str(), plain.as_str());
            if discord1 != discord2 {
                proptest::prop_assert!(c.decrypt_for_user(&enc, Some(discord2), owner1, "user").is_err());
            }
            let mut flipped = enc.clone();
            let idx = (bit / 8) % flipped.len();
            flipped[idx] ^= 1 << (bit % 8);
            proptest::prop_assert!(c.decrypt_for_user(&flipped, Some(discord1), owner1, "user").is_err());
        }
    }
}
