use rand::rngs::OsRng;
use rand::RngCore;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

pub const RECOVERY_CODE_COUNT: usize = 10;
const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789"; // Excludes ambiguous 0/O/1/I

/// Generates 10 single-use recovery codes and their user-salted SHA-256 hashes.
/// Callers display `plaintext_codes` ONCE and persist ONLY `hashes`.
pub fn generate_recovery_codes(user_id: &str) -> (Vec<String>, Vec<String>) {
    let mut plaintext_codes = Vec::with_capacity(RECOVERY_CODE_COUNT);
    let mut hashes = Vec::with_capacity(RECOVERY_CODE_COUNT);

    for _ in 0..RECOVERY_CODE_COUNT {
        let mut bytes = [0u8; 12];
        OsRng.fill_bytes(&mut bytes);
        let chars: Vec<char> = bytes
            .iter()
            .map(|b| ALPHABET[(*b as usize) % ALPHABET.len()] as char)
            .collect();
        let code = format!(
            "{}-{}-{}",
            chars[0..4].iter().collect::<String>(),
            chars[4..8].iter().collect::<String>(),
            chars[8..12].iter().collect::<String>()
        );
        let hash = hash_recovery_code(user_id, &code);
        plaintext_codes.push(code);
        hashes.push(hash);
    }

    (plaintext_codes, hashes)
}

pub fn normalize_recovery_code(input: &str) -> String {
    input
        .trim()
        .to_ascii_uppercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect()
}

pub fn hash_recovery_code(user_id: &str, code: &str) -> String {
    let normalized = normalize_recovery_code(code);
    let mut hasher = Sha256::new();
    hasher.update(b"agamotto-recovery-v1:");
    hasher.update(user_id.as_bytes());
    hasher.update(b":");
    hasher.update(normalized.as_bytes());
    hex::encode(hasher.finalize())
}

/// Checks `candidate` against stored hashes in constant time.
/// Returns `Some(index)` to remove atomically on success.
pub fn find_matching_recovery_code(
    user_id: &str,
    candidate: &str,
    stored_hashes: &[String],
) -> Option<usize> {
    let candidate_hash = hash_recovery_code(user_id, candidate);
    let candidate_bytes = candidate_hash.as_bytes();
    let mut matched: Option<usize> = None;

    for (idx, stored) in stored_hashes.iter().enumerate() {
        let eq: bool = stored.as_bytes().ct_eq(candidate_bytes).into();
        if eq && matched.is_none() {
            matched = Some(idx);
        }
    }
    matched
}
