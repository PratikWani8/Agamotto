use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::{Algorithm, Argon2, Params, Version};

use crate::errors::{AgamottoError, AppResult};

pub const MIN_PASSWORD_LENGTH: usize = 12;
pub const MAX_PASSWORD_LENGTH: usize = 128;

const COMMON_WEAK_SUBSTRINGS: &[&str] = &[
    "password", "123456", "qwerty", "letmein", "admin123", "welcome", "iloveyou", "agamotto",
    "changeme", "monkey", "dragon", "master", "football", "baseball", "trustno1", "passw0rd",
];

#[derive(Debug, Clone)]
pub struct PasswordStrength {
    pub score: u8, // 0..=4
    pub issues: Vec<String>,
}

fn build_argon2() -> Argon2<'static> {
    // OWASP-aligned Argon2id parameters suitable for interactive server auth.
    let params = Params::new(19_456, 2, 1, None).expect("valid Argon2id params");
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
}

/// Validates password policy: >= 12 chars, <= 128 chars, character diversity,
/// common-password rejection, and email local-part rejection.
pub fn validate_password(password: &str, email: Option<&str>) -> AppResult<PasswordStrength> {
    let mut issues = Vec::new();
    let len = password.chars().count();

    if len < MIN_PASSWORD_LENGTH {
        issues.push(format!(
            "Password must be at least {MIN_PASSWORD_LENGTH} characters long"
        ));
    }
    if len > MAX_PASSWORD_LENGTH {
        issues.push(format!(
            "Password must be at most {MAX_PASSWORD_LENGTH} characters long"
        ));
    }

    let has_lower = password.chars().any(|c| c.is_ascii_lowercase());
    let has_upper = password.chars().any(|c| c.is_ascii_uppercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_symbol = password.chars().any(|c| !c.is_alphanumeric());

    let classes = [has_lower, has_upper, has_digit, has_symbol]
        .into_iter()
        .filter(|&x| x)
        .count();

    if classes < 3 {
        issues.push(
            "Password must include at least 3 of: lowercase, uppercase, digits, and symbols".into(),
        );
    }

    let lower = password.to_ascii_lowercase();
    if COMMON_WEAK_SUBSTRINGS
        .iter()
        .any(|weak| lower.contains(weak))
    {
        issues.push("Password contains a commonly compromised word or pattern".into());
    }

    if has_excessive_repetition(password) {
        issues.push("Password must not repeat the same character excessively".into());
    }

    if let Some(em) = email {
        let local = em
            .split('@')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if local.len() >= 4 && lower.contains(&local) {
            issues.push("Password must not contain your email username".into());
        }
    }

    if !issues.is_empty() {
        return Err(AgamottoError::Validation(issues.join("; ")));
    }

    let mut score = 0u8;
    if len >= 12 {
        score += 1;
    }
    if len >= 16 {
        score += 1;
    }
    if classes >= 3 {
        score += 1;
    }
    if classes == 4 && len >= 14 {
        score += 1;
    }

    Ok(PasswordStrength {
        score: score.min(4),
        issues,
    })
}

pub fn hash_password(password: &str) -> AppResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = build_argon2();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AgamottoError::Internal(format!("Password hashing failed: {e}")))
}

pub fn verify_password(password: &str, phc_hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(phc_hash) else {
        return false;
    };
    build_argon2()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

/// Runs a dummy Argon2id verification against a pre-hashed random string so
/// unknown-email login responses take comparable time to wrong-password responses.
pub fn dummy_verify(password: &str) {
    const DUMMY_HASH: &str =
        "$argon2id$v=19$m=19456,t=2,p=1$c29tZXJhbmRvbXNhbHQxMjM$9j9K9zY1zL3dF6vH8mP2qR5sT7uW0xY4aB1cD3eF5gH";
    let _ = verify_password(password, DUMMY_HASH);
}

fn has_excessive_repetition(password: &str) -> bool {
    let mut prev = None;
    let mut run = 0usize;
    for ch in password.chars() {
        if prev == Some(ch) {
            run += 1;
            if run >= 4 {
                return true;
            }
        } else {
            prev = Some(ch);
            run = 1;
        }
    }
    false
}
