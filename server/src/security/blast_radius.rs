use std::sync::LazyLock;

use regex::Regex;

use crate::models::{BlastRadius, OperationType};

static OUTBOUND_NETWORK_CMD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(curl|wget|invoke-webrequest|invoke-restmethod|iwr|irm|nc|netcat|ncat|scp|sftp|rsync|ftp|telnet|socat|requests\.(post|put|get)|fetch\(|http\.request)\b",
    )
    .expect("valid regex")
});

static DEPENDENCY_INSTALL_CMD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(npm\s+install|npm\s+i\b|pnpm\s+add|pnpm\s+install|yarn\s+add|pip\s+install|pip3\s+install|poetry\s+add|cargo\s+add|cargo\s+install|go\s+get|gem\s+install|apt(-get)?\s+install|choco\s+install|winget\s+install|brew\s+install)\b",
    )
    .expect("valid regex")
});

static DESTRUCTIVE_CMD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(\brm\s+-[a-z]*r[a-z]*f|\bremove-item\b.*-recurse|\bdel\s+/[sq]|\brmdir\s+/s|\bgit\s+push\s+--force|\bgit\s+reset\s+--hard|\bdd\s+if=|\bmkfs\b|\bchmod\s+777\b)",
    )
    .expect("valid regex")
});

static SCRIPT_EXEC_CMD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(\|\s*(sh|bash|zsh|pwsh|powershell)\b|\beval\b|\bpython3?\s+-c\b|\bnode\s+-e\b|\bpowershell(\.exe)?\s+.*-enc|\bbase64\s+-d\b|\bstart-process\b)",
    )
    .expect("valid regex")
});

static SENSITIVE_FILE_REF_IN_CMD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(\.env(\.|\b|$)|id_rsa|id_ed25519|\.pem\b|\.key\b|credentials\.json|\.aws/credentials|\.npmrc|\.pypirc|\.ssh/|secrets?\.(json|ya?ml|toml|env))",
    )
    .expect("valid regex")
});

/// Approved local, read-only or standard development commands considered LOW blast radius.
static APPROVED_LOCAL_CMD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(cargo\s+(check|test|fmt|build|clippy)|git\s+(status|diff|log|branch|show)|ls\b|dir\b|pwd\b|echo\b|pytest\b|npm\s+test\b|pnpm\s+test\b|go\s+test\b|tsc\b)",
    )
    .expect("valid regex")
});

#[derive(Debug, Clone)]
pub struct BlastRadiusClassification {
    pub blast_radius: BlastRadius,
    pub reasons: Vec<String>,
    pub sensitive_target: bool,
}

/// Centralized deterministic blast-radius classifier.
/// Never relies on LLM judgments. Unknown or unclassified high-impact operations fail closed (HIGH).
pub struct BlastRadiusClassifier;

impl BlastRadiusClassifier {
    pub fn classify(
        operation: OperationType,
        target_resource: Option<&str>,
        source_resource: Option<&str>,
        command: Option<&str>,
        destination: Option<&str>,
    ) -> BlastRadiusClassification {
        let mut reasons = Vec::new();
        let mut high = false;

        let target_sensitive = target_resource.is_some_and(Self::is_sensitive_path);
        let source_sensitive = source_resource.is_some_and(Self::is_sensitive_path);
        let target_security_cfg = target_resource.is_some_and(Self::is_security_config_path);
        let target_critical = target_resource.is_some_and(Self::is_critical_path);

        if target_sensitive {
            high = true;
            reasons.push("Target resource is a sensitive file or credential store".into());
        }
        if source_sensitive {
            high = true;
            reasons.push("Source resource is a sensitive file or credential store".into());
        }
        if target_security_cfg {
            high = true;
            reasons.push("Target resource is security or agent-hook configuration".into());
        }

        if let Some(dest) = destination.map(str::trim).filter(|d| !d.is_empty()) {
            if !Self::is_loopback_destination(dest) {
                high = true;
                reasons.push("Operation targets an external network destination".into());
            }
        }

        match operation {
            OperationType::NetworkRequest => {
                high = true;
                reasons.push("Outbound network request".into());
            }
            OperationType::ExfiltrateData => {
                high = true;
                reasons.push("Potential external data transfer / exfiltration".into());
            }
            OperationType::InstallDependency => {
                high = true;
                reasons.push("Installing external dependencies".into());
            }
            OperationType::ExecuteScript => {
                high = true;
                reasons.push("Executing script".into());
            }
            OperationType::ModifySecurityConfig => {
                high = true;
                reasons.push("Modifying security configuration".into());
            }
            OperationType::FetchExternalSource => {
                high = true;
                reasons.push("Fetching untrusted external source".into());
            }
            OperationType::DeleteFile => {
                if target_critical
                    || target_sensitive
                    || target_security_cfg
                    || target_resource.is_none()
                {
                    high = true;
                    reasons.push("Deleting critical, sensitive, or unspecified file".into());
                }
            }
            OperationType::Unknown => {
                // Fail closed on unknown/unclassified operations.
                high = true;
                reasons.push(
                    "Unknown/unclassified operation fails closed to HIGH blast radius".into(),
                );
            }
            OperationType::ExecuteCommand => {
                if let Some(cmd) = command.map(str::trim).filter(|c| !c.is_empty()) {
                    let cmd_high = Self::inspect_command(cmd, &mut reasons);
                    if cmd_high {
                        high = true;
                    } else if !APPROVED_LOCAL_CMD_RE.is_match(cmd) {
                        // Fail closed for unclassified shell commands.
                        high = true;
                        reasons.push(
                            "Unclassified shell command fails closed to HIGH blast radius".into(),
                        );
                    }
                } else {
                    high = true;
                    reasons.push(
                        "Empty or missing command string fails closed to HIGH blast radius".into(),
                    );
                }
            }
            OperationType::ReadFile
            | OperationType::WriteFile
            | OperationType::EditFile
            | OperationType::RenameFile => {
                // Already escalated above if targeting sensitive or security config files.
            }
        }

        if reasons.is_empty() {
            reasons.push("Standard local low-impact project operation".into());
        }

        BlastRadiusClassification {
            blast_radius: if high {
                BlastRadius::High
            } else {
                BlastRadius::Low
            },
            reasons,
            sensitive_target: target_sensitive || source_sensitive,
        }
    }

    fn inspect_command(cmd: &str, reasons: &mut Vec<String>) -> bool {
        let mut high = false;
        if OUTBOUND_NETWORK_CMD_RE.is_match(cmd) {
            high = true;
            reasons.push("Command performs outbound network communication".into());
        }
        if SENSITIVE_FILE_REF_IN_CMD_RE.is_match(cmd) {
            high = true;
            reasons.push("Command references sensitive credential or .env file".into());
        }
        if DEPENDENCY_INSTALL_CMD_RE.is_match(cmd) {
            high = true;
            reasons.push("Command installs external dependencies".into());
        }
        if DESTRUCTIVE_CMD_RE.is_match(cmd) {
            high = true;
            reasons.push("Command performs destructive file or repository action".into());
        }
        if SCRIPT_EXEC_CMD_RE.is_match(cmd) {
            high = true;
            reasons.push("Command executes dynamic or piped script".into());
        }
        high
    }

    pub fn is_sensitive_path(path: &str) -> bool {
        let normalized = path.replace('\\', "/").to_ascii_lowercase();
        let file_name = normalized.rsplit('/').next().unwrap_or(&normalized);

        file_name == ".env"
            || file_name.starts_with(".env.")
            || file_name.ends_with(".pem")
            || file_name.ends_with(".key")
            || file_name.ends_with(".pfx")
            || file_name.ends_with(".p12")
            || file_name.ends_with(".keystore")
            || file_name == "id_rsa"
            || file_name == "id_ed25519"
            || file_name == "id_ecdsa"
            || file_name == "credentials.json"
            || file_name == "service-account.json"
            || file_name == ".npmrc"
            || file_name == ".pypirc"
            || file_name == ".netrc"
            || file_name == "secrets.json"
            || file_name == "secrets.yaml"
            || file_name == "secrets.yml"
            || file_name == "secrets.toml"
            || normalized.contains("/.ssh/")
            || normalized.starts_with(".ssh/")
            || normalized.contains("/.aws/")
            || normalized.starts_with(".aws/")
            || normalized.contains("/.gnupg/")
            || normalized.starts_with(".gnupg/")
            || normalized.contains("/secrets/")
            || normalized.starts_with("secrets/")
    }

    pub fn is_security_config_path(path: &str) -> bool {
        let normalized = path.replace('\\', "/").to_ascii_lowercase();
        normalized.starts_with(".agamotto/")
            || normalized == ".agamotto"
            || normalized.contains("/.agamotto/")
            || normalized.starts_with(".agents/hooks.json")
            || normalized.contains("/.agents/hooks.json")
            || normalized.starts_with(".claude/settings")
            || normalized.contains("/.claude/settings")
            || normalized.starts_with(".github/workflows/")
            || normalized.contains("/.github/workflows/")
            || normalized.ends_with("sshd_config")
            || normalized.ends_with("sudoers")
            || normalized.ends_with("iam_policy.json")
    }

    pub fn is_critical_path(path: &str) -> bool {
        let normalized = path.replace('\\', "/").to_ascii_lowercase();
        let file_name = normalized.rsplit('/').next().unwrap_or(&normalized);
        normalized.starts_with(".git/")
            || normalized.contains("/.git/")
            || Self::is_security_config_path(path)
            || matches!(
                file_name,
                "cargo.toml"
                    | "cargo.lock"
                    | "package.json"
                    | "package-lock.json"
                    | "pnpm-lock.yaml"
                    | "pyproject.toml"
                    | "dockerfile"
                    | "docker-compose.yml"
                    | "docker-compose.yaml"
                    | "main.rs"
                    | "lib.rs"
                    | "app.py"
            )
    }

    fn is_loopback_destination(dest: &str) -> bool {
        let lower = dest.to_ascii_lowercase();
        let host = lower
            .strip_prefix("http://")
            .or_else(|| lower.strip_prefix("https://"))
            .unwrap_or(&lower)
            .split('/')
            .next()
            .unwrap_or("")
            .split(':')
            .next()
            .unwrap_or("");
        matches!(host, "localhost" | "127.0.0.1" | "::1" | "[::1]")
    }
}
