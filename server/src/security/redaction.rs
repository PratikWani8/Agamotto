use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Map, Value};

const SENSITIVE_KEY_FRAGMENTS: &[&str] = &[
    "secret",
    "password",
    "passwd",
    "pwd",
    "token",
    "api_key",
    "apikey",
    "auth",
    "credential",
    "private_key",
    "mongodb_uri",
    "connection_string",
    "cookie",
    "bearer",
    "env_content",
    "raw_content",
    "file_content",
    "source_content",
    "dotenv",
];

static SECRET_VALUE_PATTERNS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    vec![
        // AWS access keys
        Regex::new(r"AKIA[0-9A-Z]{16}").expect("valid regex"),
        // GitHub tokens
        Regex::new(r"gh[pousr]_[A-Za-z0-9_]{20,}").expect("valid regex"),
        // OpenAI / Anthropic / Stripe style keys
        Regex::new(r"sk-[A-Za-z0-9_\-]{16,}").expect("valid regex"),
        // MongoDB connection strings with credentials
        Regex::new(r"mongodb(\+srv)?://[^\s:/]+:[^\s@]+@[^\s]+").expect("valid regex"),
        // Bearer tokens
        Regex::new(r"(?i)bearer\s+[A-Za-z0-9\-._~+/=]{16,}").expect("valid regex"),
        // PEM private key headers
        Regex::new(r"-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----[\s\S]*?-----END [A-Z0-9 ]*PRIVATE KEY-----")
            .expect("valid regex"),
        // Generic KEY=VALUE secret assignment in strings
        Regex::new(
            r"(?i)\b(API_KEY|SECRET_KEY|ACCESS_TOKEN|PASSWORD|PRIVATE_KEY|MONGODB_URI|AUTH_TOKEN)\s*=\s*[^\s,;'\x22]+",
        )
        .expect("valid regex"),
    ]
});

pub fn is_sensitive_key(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    SENSITIVE_KEY_FRAGMENTS
        .iter()
        .any(|frag| lower.contains(frag))
}

pub fn redact_string(input: &str) -> String {
    let mut out = input.to_string();
    for re in SECRET_VALUE_PATTERNS.iter() {
        out = re.replace_all(&out, "[REDACTED]").into_owned();
    }
    out
}

/// Recursively redacts sensitive keys and known secret patterns from JSON values.
/// Used before persisting audit metadata, broadcasting over WebSockets, or syncing to MongoDB.
pub fn redact_json_value(value: &Value) -> Value {
    match value {
        Value::String(s) => Value::String(redact_string(s)),
        Value::Array(arr) => Value::Array(arr.iter().map(redact_json_value).collect()),
        Value::Object(map) => {
            let mut sanitized = Map::with_capacity(map.len());
            for (k, v) in map {
                if is_sensitive_key(k) {
                    sanitized.insert(k.clone(), Value::String("[REDACTED]".to_string()));
                } else {
                    sanitized.insert(k.clone(), redact_json_value(v));
                }
            }
            Value::Object(sanitized)
        }
        other => other.clone(),
    }
}
