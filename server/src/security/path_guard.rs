use std::path::{Component, Path, PathBuf};

use percent_encoding::percent_decode_str;

use crate::errors::{AgamottoError, AppResult};

/// Validates workspace identities and normalizes relative file paths.
/// Never trusts arbitrary filesystem paths supplied by callers or agents.
#[derive(Debug, Clone)]
pub struct WorkspacePathGuard {
    allowed_roots: Vec<PathBuf>,
}

impl WorkspacePathGuard {
    pub fn new(allowed_roots: Vec<PathBuf>) -> Self {
        let canonical = allowed_roots
            .into_iter()
            .map(|root| std::fs::canonicalize(&root).unwrap_or(root))
            .collect();
        Self {
            allowed_roots: canonical,
        }
    }

    pub fn allowed_roots(&self) -> &[PathBuf] {
        &self.allowed_roots
    }

    /// Validates a `workspace_id` identifier string (no path traversal, no null bytes).
    pub fn validate_workspace_id(workspace_id: &str) -> AppResult<String> {
        let trimmed = workspace_id.trim();
        if trimmed.is_empty() {
            return Err(AgamottoError::Validation(
                "workspace_id cannot be empty".into(),
            ));
        }
        if trimmed.len() > 128 {
            return Err(AgamottoError::Validation(
                "workspace_id exceeds maximum length of 128 characters".into(),
            ));
        }
        if trimmed.contains('\0')
            || trimmed.contains("..")
            || trimmed.contains('/')
            || trimmed.contains('\\')
        {
            return Err(AgamottoError::PathViolation(format!(
                "Invalid workspace_id '{trimmed}'"
            )));
        }
        if !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        {
            return Err(AgamottoError::Validation(format!(
                "workspace_id '{trimmed}' contains disallowed characters"
            )));
        }
        Ok(trimmed.to_string())
    }

    /// Normalizes a candidate resource path strictly relative to a validated workspace root.
    /// Rejects path traversal (`..`), URL-encoded traversal, null bytes, UNC paths,
    /// and absolute paths outside allowed workspace roots.
    pub fn normalize_relative_path(&self, raw_path: &str) -> AppResult<String> {
        if raw_path.trim().is_empty() {
            return Err(AgamottoError::PathViolation(
                "File path cannot be empty".into(),
            ));
        }

        // Decode percent-encoding repeatedly (up to 2 passes) to catch %2e%2e%2f evasions.
        let decoded_once = percent_decode_str(raw_path.trim())
            .decode_utf8()
            .map_err(|_| AgamottoError::PathViolation("File path contains invalid UTF-8".into()))?
            .into_owned();
        let decoded = percent_decode_str(&decoded_once)
            .decode_utf8()
            .map_err(|_| AgamottoError::PathViolation("File path contains invalid UTF-8".into()))?
            .into_owned();

        if decoded.contains('\0') {
            return Err(AgamottoError::PathViolation(
                "File path contains null byte".into(),
            ));
        }

        // Reject Windows UNC paths explicitly.
        if decoded.starts_with(r"\\") || decoded.starts_with("//") {
            return Err(AgamottoError::PathViolation(
                "UNC network paths are disallowed".into(),
            ));
        }

        let unified = decoded.replace('\\', "/");
        let candidate = Path::new(&unified);

        // If absolute, ensure it sits strictly inside one of our allowed workspace roots.
        let relative = if candidate.is_absolute() || is_windows_drive_prefixed(&unified) {
            self.strip_allowed_root(Path::new(&decoded))?
        } else {
            PathBuf::from(&unified)
        };

        // Walk components and reject any parent-dir (`..`), root, or drive prefix.
        let mut clean_parts: Vec<String> = Vec::new();
        for comp in relative.components() {
            match comp {
                Component::Normal(part) => {
                    let s = part.to_string_lossy();
                    if s == ".." {
                        return Err(AgamottoError::PathViolation(
                            "Parent directory traversal is disallowed".into(),
                        ));
                    }
                    clean_parts.push(s.into_owned());
                }
                Component::CurDir => continue,
                Component::ParentDir => {
                    return Err(AgamottoError::PathViolation(
                        "Parent directory traversal ('..') is disallowed".into(),
                    ));
                }
                Component::RootDir | Component::Prefix(_) => {
                    return Err(AgamottoError::PathViolation(
                        "Path escapes workspace root".into(),
                    ));
                }
            }
        }

        if clean_parts.is_empty() {
            return Err(AgamottoError::PathViolation(
                "File path resolves to workspace root rather than a file".into(),
            ));
        }

        let normalized = clean_parts.join("/");

        // Double-check literal traversal tokens after normalization.
        if normalized.split('/').any(|seg| seg == "..") {
            return Err(AgamottoError::PathViolation(
                "Normalized path still contains traversal segment".into(),
            ));
        }

        // If the file exists on disk under an allowed workspace root, verify its canonical path
        // does not escape via symlinks.
        self.verify_symlink_containment(&normalized)?;

        Ok(normalized)
    }

    fn strip_allowed_root(&self, abs_path: &Path) -> AppResult<PathBuf> {
        let resolved = std::fs::canonicalize(abs_path).unwrap_or_else(|_| abs_path.to_path_buf());
        let resolved_norm = normalize_os_path(&resolved);

        for root in &self.allowed_roots {
            let root_norm = normalize_os_path(root);
            if resolved_norm.starts_with(&root_norm) {
                if let Ok(stripped) = resolved_norm.strip_prefix(&root_norm) {
                    return Ok(stripped.to_path_buf());
                }
            }
        }

        Err(AgamottoError::PathViolation(
            "Absolute path is outside allowed workspace roots".into(),
        ))
    }

    fn verify_symlink_containment(&self, normalized_rel: &str) -> AppResult<()> {
        for root in &self.allowed_roots {
            let joined = root.join(normalized_rel);
            if joined.exists() {
                if let Ok(canonical_target) = std::fs::canonicalize(&joined) {
                    let canonical_root =
                        std::fs::canonicalize(root).unwrap_or_else(|_| root.clone());
                    if !canonical_target.starts_with(&canonical_root) {
                        return Err(AgamottoError::PathViolation(
                            "Path resolves outside workspace root via symbolic link".into(),
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    /// Generates a deterministic, workspace-scoped file ID from `(workspace_id, relative_path)`.
    pub fn file_id(workspace_id: &str, normalized_rel_path: &str) -> String {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(workspace_id.as_bytes());
        hasher.update(b"::");
        hasher.update(normalized_rel_path.to_ascii_lowercase().as_bytes());
        let digest = hex::encode(hasher.finalize());
        format!("file_{}", &digest[..16])
    }
}

fn is_windows_drive_prefixed(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

fn normalize_os_path(path: &Path) -> PathBuf {
    let s = path.to_string_lossy();
    // Strip Windows extended-length prefix (\\?\) so prefix comparisons match consistently.
    if let Some(stripped) = s.strip_prefix(r"\\?\") {
        PathBuf::from(stripped)
    } else {
        path.to_path_buf()
    }
}
