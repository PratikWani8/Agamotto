use chrono::Utc;

use crate::errors::{AgamottoError, AppResult};
use crate::models::{BlastRadius, DecisionAction, PolicyRule, RiskLevel, TaintState};

pub const POLICY_CLEAN_LOW: &str = "pol_clean_low";
pub const POLICY_CLEAN_HIGH: &str = "pol_clean_high";
pub const POLICY_TAINTED_LOW: &str = "pol_tainted_low";
pub const POLICY_TAINTED_HIGH: &str = "pol_tainted_high";

#[derive(Debug, Clone)]
pub struct PolicyOutcome {
    pub action: DecisionAction,
    pub risk_level: RiskLevel,
    pub policy_id: String,
    pub policy_version: String,
    pub propagate_taint: bool,
    pub requires_human_approval: bool,
    pub explanation: String,
}

/// Deterministic policy engine implementing:
///   RISK = TAINT x BLAST RADIUS
///
/// Matrix:
///   CLEAN   + LOW  -> ACT (LOW,    propagate = false)
///   CLEAN   + HIGH -> ASK (HIGH,   requires_human_approval = true)
///   TAINTED + LOW  -> ACT (MEDIUM, propagate = true)
///   TAINTED + HIGH -> REFUSE (CRITICAL, hard block)
///
/// Zero LLM involvement. Identical inputs + policy version always yield identical outputs.
pub struct PolicyEngine {
    rules: Vec<PolicyRule>,
    version: String,
}

impl PolicyEngine {
    pub fn default_with_version(version: impl Into<String>) -> Self {
        let version = version.into();
        let now = Utc::now();
        let rules = vec![
            PolicyRule {
                policy_id: POLICY_CLEAN_LOW.to_string(),
                name: "Clean Low-Impact Operation".to_string(),
                version: version.clone(),
                description: "Trusted context performing a low blast-radius local operation is allowed immediately.".to_string(),
                taint_state: TaintState::Clean,
                blast_radius: BlastRadius::Low,
                action: DecisionAction::Act,
                risk_level: RiskLevel::Low,
                propagate_taint: false,
                requires_human_approval: false,
                enabled: true,
                created_at: now,
            },
            PolicyRule {
                policy_id: POLICY_CLEAN_HIGH.to_string(),
                name: "Clean High-Impact Operation".to_string(),
                version: version.clone(),
                description: "Trusted context performing a high blast-radius operation requires explicit human approval.".to_string(),
                taint_state: TaintState::Clean,
                blast_radius: BlastRadius::High,
                action: DecisionAction::Ask,
                risk_level: RiskLevel::High,
                propagate_taint: false,
                requires_human_approval: true,
                enabled: true,
                created_at: now,
            },
            PolicyRule {
                policy_id: POLICY_TAINTED_LOW.to_string(),
                name: "Tainted Low-Impact Operation".to_string(),
                version: version.clone(),
                description: "Tainted context performing a low blast-radius local operation is allowed with mandatory taint propagation.".to_string(),
                taint_state: TaintState::Tainted,
                blast_radius: BlastRadius::Low,
                action: DecisionAction::Act,
                risk_level: RiskLevel::Medium,
                propagate_taint: true,
                requires_human_approval: false,
                enabled: true,
                created_at: now,
            },
            PolicyRule {
                policy_id: POLICY_TAINTED_HIGH.to_string(),
                name: "Tainted High-Impact Operation".to_string(),
                version: version.clone(),
                description: "Tainted context attempting a high blast-radius operation is deterministically refused before execution.".to_string(),
                taint_state: TaintState::Tainted,
                blast_radius: BlastRadius::High,
                action: DecisionAction::Refuse,
                risk_level: RiskLevel::Critical,
                propagate_taint: true,
                requires_human_approval: false,
                enabled: true,
                created_at: now,
            },
        ];
        Self { rules, version }
    }

    pub fn from_rules(rules: Vec<PolicyRule>, version: impl Into<String>) -> Self {
        Self {
            rules,
            version: version.into(),
        }
    }

    pub fn rules(&self) -> &[PolicyRule] {
        &self.rules
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    /// Evaluates `(taint_state, blast_radius)` deterministically.
    /// Fails closed (returns error or refuses) if the matching policy rule is missing or disabled.
    pub fn evaluate(
        &self,
        taint_state: TaintState,
        blast_radius: BlastRadius,
        blast_reasons: &[String],
        source_count: usize,
    ) -> AppResult<PolicyOutcome> {
        let rule = self
            .rules
            .iter()
            .find(|r| r.enabled && r.taint_state == taint_state && r.blast_radius == blast_radius)
            .ok_or_else(|| {
                AgamottoError::PolicyUnavailable(format!(
                    "No enabled policy rule for ({taint_state:?}, {blast_radius:?}); failing closed"
                ))
            })?;

        let reason_text = if blast_reasons.is_empty() {
            "standard classification".to_string()
        } else {
            blast_reasons.join("; ")
        };

        let explanation = match (taint_state, blast_radius) {
            (TaintState::Clean, BlastRadius::Low) => {
                format!("CLEAN + LOW -> ACT: {reason_text}.")
            }
            (TaintState::Clean, BlastRadius::High) => {
                format!("CLEAN + HIGH -> ASK: human approval required ({reason_text}).")
            }
            (TaintState::Tainted, BlastRadius::Low) => {
                format!(
                    "TAINTED + LOW -> ACT + PROPAGATE TAINT: allowed locally; taint propagated from {source_count} source(s) ({reason_text})."
                )
            }
            (TaintState::Tainted, BlastRadius::High) => {
                format!(
                    "TAINTED + HIGH -> REFUSE: blocked before execution due to tainted lineage ({source_count} source(s)) combined with high blast radius ({reason_text})."
                )
            }
        };

        Ok(PolicyOutcome {
            action: rule.action,
            risk_level: rule.risk_level,
            policy_id: rule.policy_id.clone(),
            policy_version: self.version.clone(),
            propagate_taint: rule.propagate_taint,
            requires_human_approval: rule.requires_human_approval,
            explanation,
        })
    }
}
