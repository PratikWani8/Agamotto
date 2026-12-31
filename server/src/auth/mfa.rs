use totp_rs::{Algorithm, Secret, TOTP};

use crate::errors::{AgamottoError, AppResult};

pub struct MfaEnrollmentData {
    pub manual_secret_base32: String,
    pub otpauth_uri: String,
    pub qr_code_data_url: String,
}

/// Generates a fresh RFC 6238 TOTP secret, otpauth URI, and QR code PNG data URL
/// compatible with Google Authenticator, Microsoft Authenticator, and Authy.
pub fn generate_enrollment(issuer: &str, account_email: &str) -> AppResult<MfaEnrollmentData> {
    let secret = Secret::generate_secret();
    let base32 = secret.to_encoded().to_string();
    let raw = secret
        .to_bytes()
        .map_err(|e| AgamottoError::Internal(format!("TOTP secret generation error: {e}")))?;

    let totp = TOTP::new(
        Algorithm::SHA1,
        6,
        1,
        30,
        raw,
        Some(issuer.to_string()),
        account_email.to_string(),
    )
    .map_err(|e| AgamottoError::Internal(format!("TOTP init failed: {e}")))?;

    let otpauth_uri = totp.get_url();
    let qr_base64 = totp
        .get_qr_base64()
        .map_err(|e| AgamottoError::Internal(format!("QR code generation failed: {e}")))?;

    Ok(MfaEnrollmentData {
        manual_secret_base32: base32,
        otpauth_uri,
        qr_code_data_url: format!("data:image/png;base64,{qr_base64}"),
    })
}

/// Verifies a 6-digit RFC 6238 TOTP code allowing ±1 time step (30s skew).
pub fn verify_code(base32_secret: &str, code: &str, issuer: &str, account_email: &str) -> bool {
    let cleaned: String = code.chars().filter(|c| c.is_ascii_digit()).collect();
    if cleaned.len() != 6 {
        return false;
    }

    let Ok(secret) = Secret::Encoded(base32_secret.to_string()).to_bytes() else {
        return false;
    };

    let Ok(totp) = TOTP::new(
        Algorithm::SHA1,
        6,
        1,
        30,
        secret,
        Some(issuer.to_string()),
        account_email.to_string(),
    ) else {
        return false;
    };

    totp.check_current(&cleaned).unwrap_or(false)
}
