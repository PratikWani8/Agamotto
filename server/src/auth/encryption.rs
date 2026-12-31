use aes_gcm::aead::{Aead, KeyInit, OsRng};
use aes_gcm::{AeadCore, Aes256Gcm, Nonce};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;

use crate::errors::{AgamottoError, AppResult};

/// AES-256-GCM cipher for encrypting sensitive auth material (TOTP secrets) at rest.
/// The key lives strictly in environment configuration outside redb and MongoDB.
#[derive(Clone)]
pub struct SecretCipher {
    key: [u8; 32],
}

impl SecretCipher {
    pub fn from_key(key: [u8; 32]) -> Self {
        Self { key }
    }

    pub fn from_optional_or_ephemeral(key: Option<[u8; 32]>) -> Self {
        match key {
            Some(k) => Self { key: k },
            None => {
                tracing::warn!(
                    "AUTH_ENCRYPTION_KEY not set (development loopback only); generating ephemeral in-memory key — enrolled TOTP secrets will not persist across restarts"
                );
                let mut k = [0u8; 32];
                aes_gcm::aead::rand_core::RngCore::fill_bytes(&mut OsRng, &mut k);
                Self { key: k }
            }
        }
    }

    pub fn encrypt(&self, plaintext: &str) -> AppResult<String> {
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|e| AgamottoError::Internal(format!("Cipher init failed: {e}")))?;
        let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
        let ciphertext = cipher
            .encrypt(&nonce, plaintext.as_bytes())
            .map_err(|e| AgamottoError::Internal(format!("Secret encryption failed: {e}")))?;

        let mut combined = Vec::with_capacity(12 + ciphertext.len());
        combined.extend_from_slice(&nonce);
        combined.extend_from_slice(&ciphertext);
        Ok(BASE64.encode(combined))
    }

    pub fn decrypt(&self, encoded: &str) -> AppResult<String> {
        let raw = BASE64
            .decode(encoded)
            .map_err(|_| AgamottoError::Internal("Corrupted encrypted secret encoding".into()))?;
        if raw.len() < 13 {
            return Err(AgamottoError::Internal(
                "Corrupted encrypted secret payload".into(),
            ));
        }
        let (nonce_bytes, ct_bytes) = raw.split_at(12);
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|e| AgamottoError::Internal(format!("Cipher init failed: {e}")))?;
        let plaintext = cipher
            .decrypt(Nonce::from_slice(nonce_bytes), ct_bytes)
            .map_err(|_| {
                AgamottoError::Internal(
                    "Failed to decrypt secret (check AUTH_ENCRYPTION_KEY)".into(),
                )
            })?;
        String::from_utf8(plaintext)
            .map_err(|_| AgamottoError::Internal("Decrypted secret is invalid UTF-8".into()))
    }
}
