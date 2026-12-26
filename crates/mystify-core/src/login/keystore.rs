//! Hardware-backed Android Keystore envelope for private session & proxy files.
//!
//! The Rust layer delegates AES-256-GCM encryption/decryption to the Kotlin
//! `com.mystify.android.security.KeystoreBridge` via a registered [`KeystoreProvider`].
//! This module always fails closed when no provider is initialized so secrets are
//! never written to disk in plaintext.

use super::SpotifyError;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::io;
use std::sync::Arc;
#[cfg(not(test))]
use std::sync::RwLock;
use zeroize::Zeroizing;

pub trait KeystoreProvider: Send + Sync {
    fn encrypt(&self, plaintext: &[u8]) -> io::Result<Vec<u8>>;
    fn decrypt(&self, ciphertext: &[u8]) -> io::Result<Vec<u8>>;
}

#[cfg(not(test))]
static PROVIDER: RwLock<Option<Arc<dyn KeystoreProvider>>> = RwLock::new(None);

#[cfg(not(test))]
pub fn register_provider(provider: Arc<dyn KeystoreProvider>) {
    *PROVIDER.write().unwrap_or_else(|e| e.into_inner()) = Some(provider);
}

#[cfg(not(test))]
fn get_provider() -> io::Result<Arc<dyn KeystoreProvider>> {
    PROVIDER
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotConnected,
                "Android Keystore provider not initialized",
            )
        })
}

#[cfg(test)]
thread_local! {
    static TEST_PROVIDER: std::cell::RefCell<Option<Arc<dyn KeystoreProvider>>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub fn register_provider(provider: Arc<dyn KeystoreProvider>) {
    TEST_PROVIDER.with(|slot| *slot.borrow_mut() = Some(provider));
}

#[cfg(test)]
fn get_provider() -> io::Result<Arc<dyn KeystoreProvider>> {
    TEST_PROVIDER.with(|slot| {
        slot.borrow().clone().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotConnected,
                "Android Keystore provider not initialized",
            )
        })
    })
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum PrivateFile<T> {
    Protected {
        android_keystore_v1: String,
    },
    #[serde(skip_serializing)]
    Legacy(T),
}

pub(crate) fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>, SpotifyError> {
    let provider = get_provider()?;
    let plaintext = Zeroizing::new(serde_json::to_vec(value)?);
    let encrypted = provider.encrypt(&plaintext)?;
    Ok(serde_json::to_vec(&PrivateFile::<T>::Protected {
        android_keystore_v1: STANDARD.encode(&encrypted),
    })?)
}

pub(crate) fn decode<T: DeserializeOwned>(bytes: Vec<u8>) -> Result<(T, bool), SpotifyError> {
    let bytes = Zeroizing::new(bytes);
    match serde_json::from_slice(&bytes)? {
        PrivateFile::Protected {
            android_keystore_v1,
        } => {
            let encrypted = Zeroizing::new(
                STANDARD
                    .decode(android_keystore_v1)
                    .map_err(|_| io::Error::from(io::ErrorKind::InvalidData))?,
            );
            let provider = get_provider()?;
            let plaintext = Zeroizing::new(provider.decrypt(&encrypted)?);
            Ok((serde_json::from_slice(&plaintext)?, false))
        }
        PrivateFile::Legacy(value) => Ok((value, true)),
    }
}

/// Verifies the registered Keystore provider end-to-end in memory without
/// touching the user's real `session.json` on disk.
pub fn self_test_roundtrip() -> Result<bool, SpotifyError> {
    let probe = crate::login::StoredSession {
        access_token: "selftest-access-probe".into(),
        refresh_token: "selftest-refresh-probe".into(),
        expires_at_ms: 42,
        scope: Some("streaming".into()),
        username: Some("selftest".into()),
    };
    let encoded = encode(&probe)?;
    let as_text = std::str::from_utf8(&encoded)
        .map_err(|_| io::Error::from(io::ErrorKind::InvalidData))?;
    if as_text.contains(&probe.access_token) || as_text.contains(&probe.refresh_token) {
        return Ok(false);
    }
    let (decoded, legacy): (crate::login::StoredSession, bool) = decode(encoded)?;
    Ok(!legacy && decoded.refresh_token == probe.refresh_token)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::login::{read_session, rotate_session, StoredSession};
    use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM, NONCE_LEN};
    use ring::rand::{SecureRandom, SystemRandom};
    use std::fs;
    use std::path::Path;
    use std::time::Instant;

    const TEST_AAD: &[u8] = b"mystify-android-session-v1";

    struct RingAeadProvider([u8; 32]);

    impl KeystoreProvider for RingAeadProvider {
        fn encrypt(&self, plaintext: &[u8]) -> io::Result<Vec<u8>> {
            let mut nonce_bytes = [0u8; NONCE_LEN];
            SystemRandom::new()
                .fill(&mut nonce_bytes)
                .map_err(|_| io::Error::other("nonce gen failed"))?;
            let unbound = UnboundKey::new(&AES_256_GCM, &self.0)
                .map_err(|_| io::Error::other("key init failed"))?;
            let key = LessSafeKey::new(unbound);
            let mut buf = Zeroizing::new(plaintext.to_vec());
            key.seal_in_place_append_tag(
                Nonce::assume_unique_for_key(nonce_bytes),
                Aad::from(TEST_AAD),
                &mut *buf,
            )
            .map_err(|_| io::Error::other("encrypt failed"))?;
            let mut out = Vec::with_capacity(NONCE_LEN + buf.len());
            out.extend_from_slice(&nonce_bytes);
            out.extend_from_slice(&buf);
            Ok(out)
        }

        fn decrypt(&self, ciphertext: &[u8]) -> io::Result<Vec<u8>> {
            if ciphertext.len() < NONCE_LEN + AES_256_GCM.tag_len() {
                return Err(io::Error::from(io::ErrorKind::InvalidData));
            }
            let unbound = UnboundKey::new(&AES_256_GCM, &self.0)
                .map_err(|_| io::Error::other("key init failed"))?;
            let key = LessSafeKey::new(unbound);
            let mut nonce_bytes = [0u8; NONCE_LEN];
            nonce_bytes.copy_from_slice(&ciphertext[..NONCE_LEN]);
            let mut buf = Zeroizing::new(ciphertext[NONCE_LEN..].to_vec());
            let plain = key
                .open_in_place(
                    Nonce::assume_unique_for_key(nonce_bytes),
                    Aad::from(TEST_AAD),
                    &mut buf,
                )
                .map_err(|_| io::Error::from(io::ErrorKind::InvalidData))?;
            Ok(plain.to_vec())
        }
    }

    fn clear_provider() {
        TEST_PROVIDER.with(|slot| *slot.borrow_mut() = None);
    }

    fn set_test_key(key: [u8; 32]) {
        register_provider(Arc::new(RingAeadProvider(key)));
    }

    fn example() -> StoredSession {
        StoredSession {
            access_token: "fake-android-access-token".into(),
            refresh_token: "fake-android-refresh-token".into(),
            expires_at_ms: 123456,
            scope: Some("streaming".into()),
            username: Some("android-listener".into()),
        }
    }

    fn assert_protected_envelope(bytes: &[u8], expected: &StoredSession) {
        let json = std::str::from_utf8(bytes).unwrap();
        assert!(!json.contains(&expected.access_token));
        assert!(!json.contains(&expected.refresh_token));
        assert!(!json.contains("android-listener"));
        let value: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(value.as_object().unwrap().len(), 1);
        assert!(value["android_keystore_v1"].is_string());
        let (loaded, legacy): (StoredSession, bool) = decode(bytes.to_vec()).unwrap();
        assert!(!legacy);
        assert_eq!(loaded.access_token, expected.access_token);
        assert_eq!(loaded.refresh_token, expected.refresh_token);
        assert_eq!(loaded.expires_at_ms, expected.expires_at_ms);
        assert_eq!(loaded.scope, expected.scope);
        assert_eq!(loaded.username, expected.username);
    }

    fn write_keystore_file(path: &Path, session: &StoredSession) {
        let data = encode(session).unwrap();
        fs::write(path, data).unwrap();
    }

    #[test]
    fn roundtrip_encrypts_session_with_no_plaintext_tokens() {
        set_test_key([0x11; 32]);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("session.json");
        let s = example();
        write_keystore_file(&path, &s);
        let raw = fs::read(&path).unwrap();
        assert_protected_envelope(&raw, &s);
    }

    #[test]
    fn fails_closed_when_provider_uninitialized() {
        clear_provider();
        assert!(encode(&example()).is_err());

        set_test_key([0x22; 32]);
        let encrypted = encode(&example()).unwrap();
        clear_provider();
        assert!(decode::<StoredSession>(encrypted).is_err());
    }

    #[test]
    fn wrong_key_and_tampered_ciphertext_are_rejected() {
        set_test_key([0x33; 32]);
        let valid = encode(&example()).unwrap();

        // Wrong key must fail decryption.
        set_test_key([0x44; 32]);
        assert!(decode::<StoredSession>(valid.clone()).is_err());

        // Restore right key and tamper last byte of ciphertext tag.
        set_test_key([0x33; 32]);
        let mut parsed: serde_json::Value = serde_json::from_slice(&valid).unwrap();
        let mut raw = STANDARD
            .decode(parsed["android_keystore_v1"].as_str().unwrap())
            .unwrap();
        let last = raw.len() - 1;
        raw[last] ^= 0x55;
        parsed["android_keystore_v1"] = serde_json::Value::String(STANDARD.encode(&raw));
        let tampered = serde_json::to_vec(&parsed).unwrap();
        assert!(decode::<StoredSession>(tampered).is_err());

        // Truncated / invalid base64 payloads must fail.
        for bad in [
            br#"{"android_keystore_v1":"!!!"}"#.as_slice(),
            br#"{"android_keystore_v1":"YWJj"}"#.as_slice(),
            br#"{"#,
        ] {
            assert!(decode::<StoredSession>(bad.to_vec()).is_err());
        }
    }

    #[test]
    fn legacy_plaintext_returns_migration_flag_once() {
        set_test_key([0x55; 32]);
        let legacy_bytes = serde_json::to_vec_pretty(&example()).unwrap();
        let (loaded, needs_migration): (StoredSession, bool) = decode(legacy_bytes).unwrap();
        assert!(needs_migration);
        assert_eq!(loaded.refresh_token, example().refresh_token);

        let migrated = encode(&loaded).unwrap();
        assert_protected_envelope(&migrated, &example());
    }

    #[test]
    fn two_encryptions_produce_distinct_ciphertexts() {
        set_test_key([0x66; 32]);
        let first = encode(&example()).unwrap();
        let second = encode(&example()).unwrap();
        assert_ne!(first, second);
    }

    #[test]
    fn perf_100_roundtrips_under_budget() {
        set_test_key([0x77; 32]);
        let s = example();
        let start = Instant::now();
        for _ in 0..100 {
            let ct = encode(&s).unwrap();
            let (pt, legacy): (StoredSession, bool) = decode(ct).unwrap();
            assert!(!legacy);
            assert_eq!(pt.refresh_token, s.refresh_token);
        }
        let elapsed_ms = start.elapsed().as_millis();
        println!("keystore_100_roundtrips_ms={elapsed_ms}");
        assert!(elapsed_ms < 5_000, "unexpectedly slow: {elapsed_ms}ms");
    }

    #[test]
    fn read_and_rotate_helpers_stay_consistent() {
        // On non-Android host builds, read_session/rotate_session use the host backend;
        // verify our keystore decode/encode stays consistent on real temp paths.
        set_test_key([0x88; 32]);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("host-check.json");
        let old = example();
        fs::write(&path, serde_json::to_vec(&old).unwrap()).unwrap();
        let loaded = read_session(&path).unwrap();
        assert_eq!(loaded.refresh_token, old.refresh_token);
        rotate_session(&path, &old.refresh_token, "rot-r", "rot-a", 999).unwrap();
        let rotated = read_session(&path).unwrap();
        assert_eq!(rotated.refresh_token, "rot-r");
    }
}
