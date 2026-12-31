use url::Url;
use uuid::Uuid;
use webauthn_rs::prelude::{
    Passkey, PasskeyAuthentication, PasskeyRegistration, PublicKeyCredential,
    RegisterPublicKeyCredential, Webauthn, WebauthnBuilder,
};

use crate::config::AuthConfig;
use crate::errors::{AgamottoError, AppResult};

/// Pure-Rust WebAuthn / Passkey service backed by `webauthn-rs` (RustCrypto, no OpenSSL).
/// Validates RP ID, allowed origin, challenge expiration, and cryptographic signatures.
#[derive(Clone)]
pub struct PasskeyService {
    webauthn: Option<Webauthn>,
}

impl PasskeyService {
    pub fn from_config(cfg: &AuthConfig) -> Self {
        let Ok(origin) = Url::parse(&cfg.webauthn_rp_origin) else {
            tracing::warn!(
                origin = %cfg.webauthn_rp_origin,
                "invalid WEBAUTHN_RP_ORIGIN; passkey support disabled"
            );
            return Self { webauthn: None };
        };

        let built = WebauthnBuilder::new(&cfg.webauthn_rp_id, &origin)
            .and_then(|b| b.rp_name(&cfg.webauthn_rp_name).build());

        match built {
            Ok(w) => Self { webauthn: Some(w) },
            Err(err) => {
                tracing::warn!(error = %err, "failed to initialize WebAuthn RP; passkey support disabled");
                Self { webauthn: None }
            }
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.webauthn.is_some()
    }

    fn require_rp(&self) -> AppResult<&Webauthn> {
        self.webauthn.as_ref().ok_or_else(|| {
            AgamottoError::Config("WebAuthn / passkeys are not properly configured".into())
        })
    }

    pub fn start_registration(
        &self,
        user_id: &str,
        email: &str,
        display_name: &str,
        existing_passkeys: &[Passkey],
    ) -> AppResult<(serde_json::Value, String)> {
        let rp = self.require_rp()?;
        let uid = deterministic_uuid(user_id);
        let exclude: Vec<_> = existing_passkeys
            .iter()
            .map(|p| p.cred_id().clone())
            .collect();

        let (ccr, reg_state) = rp
            .start_passkey_registration(uid, email, display_name, Some(exclude))
            .map_err(|e| {
                AgamottoError::Internal(format!("Passkey registration start failed: {e}"))
            })?;

        let options = serde_json::to_value(&ccr)
            .map_err(|e| AgamottoError::Internal(format!("Failed to serialize challenge: {e}")))?;
        let state_json = serde_json::to_string(&reg_state)
            .map_err(|e| AgamottoError::Internal(format!("Failed to serialize reg state: {e}")))?;

        Ok((options, state_json))
    }

    pub fn finish_registration(
        &self,
        credential_json: &serde_json::Value,
        reg_state_json: &str,
    ) -> AppResult<Passkey> {
        let rp = self.require_rp()?;
        let reg_cred: RegisterPublicKeyCredential = serde_json::from_value(credential_json.clone())
            .map_err(|e| {
                AgamottoError::Validation(format!("Invalid WebAuthn registration payload: {e}"))
            })?;
        let reg_state: PasskeyRegistration =
            serde_json::from_str(reg_state_json).map_err(|_| {
                AgamottoError::Internal("Corrupted passkey registration challenge state".into())
            })?;

        rp.finish_passkey_registration(&reg_cred, &reg_state)
            .map_err(|e| {
                AgamottoError::Unauthorized(format!(
                    "Passkey registration verification failed: {e}"
                ))
            })
    }

    pub fn start_authentication(
        &self,
        passkeys: &[Passkey],
    ) -> AppResult<(serde_json::Value, String)> {
        let rp = self.require_rp()?;
        if passkeys.is_empty() {
            return Err(AgamottoError::NotFound(
                "No passkeys registered for this account".into(),
            ));
        }
        let (rcr, auth_state) = rp
            .start_passkey_authentication(passkeys)
            .map_err(|e| AgamottoError::Internal(format!("Passkey login start failed: {e}")))?;
        let options = serde_json::to_value(&rcr)
            .map_err(|e| AgamottoError::Internal(format!("Failed to serialize challenge: {e}")))?;
        let state_json = serde_json::to_string(&auth_state)
            .map_err(|e| AgamottoError::Internal(format!("Failed to serialize auth state: {e}")))?;

        Ok((options, state_json))
    }

    pub fn finish_authentication(
        &self,
        credential_json: &serde_json::Value,
        auth_state_json: &str,
    ) -> AppResult<webauthn_rs::prelude::AuthenticationResult> {
        let rp = self.require_rp()?;
        let auth_cred: PublicKeyCredential = serde_json::from_value(credential_json.clone())
            .map_err(|e| {
                AgamottoError::Validation(format!("Invalid WebAuthn authentication payload: {e}"))
            })?;
        let auth_state: PasskeyAuthentication =
            serde_json::from_str(auth_state_json).map_err(|_| {
                AgamottoError::Internal("Corrupted passkey authentication challenge state".into())
            })?;

        rp.finish_passkey_authentication(&auth_cred, &auth_state)
            .map_err(|e| AgamottoError::Unauthorized(format!("Passkey verification failed: {e}")))
    }
}

/// Converts Agamotto string user ID into a stable UUID for WebAuthn user handle.
fn deterministic_uuid(user_id: &str) -> Uuid {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(b"agamotto-webauthn-uid:");
    hasher.update(user_id.as_bytes());
    let hash = hasher.finalize();
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&hash[..16]);
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    Uuid::from_bytes(bytes)
}
