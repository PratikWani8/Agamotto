use chrono::{DateTime, Duration, Utc};

use crate::auth::models::{AuthPrincipal, Permission, Role};
use crate::errors::{AgamottoError, AppResult};

/// Authoritative server-side RBAC matrix (deny by default).
pub fn permissions_for_role(role: Role) -> Vec<Permission> {
    match role {
        Role::Administrator => vec![
            Permission::DashboardRead,
            Permission::AgentsRead,
            Permission::AgentsWrite,
            Permission::SessionsRead,
            Permission::SessionsWrite,
            Permission::SourcesRead,
            Permission::SourcesWrite,
            Permission::FilesRead,
            Permission::FilesWrite,
            Permission::LineageRead,
            Permission::DecisionsRead,
            Permission::DecisionsEvaluate,
            Permission::ApprovalsRead,
            Permission::ApprovalsResolve,
            Permission::AuditRead,
            Permission::PoliciesRead,
            Permission::PoliciesWrite,
            Permission::IntegrationsRead,
            Permission::IntegrationsWrite,
            Permission::UsersRead,
            Permission::UsersManage,
            Permission::AuthSettingsManage,
            Permission::SessionsManageOwn,
            Permission::SessionsManageAll,
            Permission::WsSubscribe,
        ],
        Role::SecurityOperator => vec![
            Permission::DashboardRead,
            Permission::AgentsRead,
            Permission::SessionsRead,
            Permission::SourcesRead,
            Permission::FilesRead,
            Permission::LineageRead,
            Permission::DecisionsRead,
            Permission::DecisionsEvaluate,
            Permission::ApprovalsRead,
            Permission::ApprovalsResolve,
            Permission::AuditRead,
            Permission::PoliciesRead,
            Permission::IntegrationsRead,
            Permission::SessionsManageOwn,
            Permission::WsSubscribe,
        ],
        Role::ReadOnlyAuditor => vec![
            Permission::DashboardRead,
            Permission::AgentsRead,
            Permission::SessionsRead,
            Permission::SourcesRead,
            Permission::FilesRead,
            Permission::LineageRead,
            Permission::DecisionsRead,
            Permission::ApprovalsRead,
            Permission::AuditRead,
            Permission::PoliciesRead,
            Permission::IntegrationsRead,
            Permission::SessionsManageOwn,
            Permission::WsSubscribe,
        ],
    }
}

pub fn has_permission(principal: &AuthPrincipal, required: Permission) -> bool {
    match principal {
        AuthPrincipal::User { permissions, .. } => permissions.contains(&required),
        AuthPrincipal::Machine { can_approve } => match required {
            Permission::ApprovalsResolve => *can_approve,
            Permission::UsersRead
            | Permission::UsersManage
            | Permission::AuthSettingsManage
            | Permission::SessionsManageOwn
            | Permission::SessionsManageAll
            | Permission::PoliciesWrite => false,
            _ => true,
        },
        AuthPrincipal::LoopbackDev => true,
    }
}

pub fn require_permission(principal: &AuthPrincipal, required: Permission) -> AppResult<()> {
    if has_permission(principal, required) {
        Ok(())
    } else {
        Err(AgamottoError::Forbidden(format!(
            "Insufficient permissions: requires {required:?}"
        )))
    }
}

pub fn is_step_up_valid(
    step_up_verified_at: Option<DateTime<Utc>>,
    step_up_ttl_seconds: i64,
    now: DateTime<Utc>,
) -> bool {
    match step_up_verified_at {
        Some(ts) => now < ts + Duration::seconds(step_up_ttl_seconds),
        None => false,
    }
}

/// Requires fresh step-up authentication for critical user operations.
/// Machine-to-machine tokens with explicit APPROVAL_AUTH_TOKEN and loopback-dev mode
/// preserve backward compatibility for automated hook/test pipelines.
pub fn require_step_up(principal: &AuthPrincipal, step_up_ttl_seconds: i64) -> AppResult<()> {
    match principal {
        AuthPrincipal::User {
            step_up_verified_at,
            ..
        } => {
            if is_step_up_valid(*step_up_verified_at, step_up_ttl_seconds, Utc::now()) {
                Ok(())
            } else {
                Err(AgamottoError::Forbidden(
                    "STEP_UP_REQUIRED: Please re-verify your password (and MFA if enabled) to perform this critical operation".into(),
                ))
            }
        }
        AuthPrincipal::Machine { can_approve } => {
            if *can_approve {
                Ok(())
            } else {
                Err(AgamottoError::Forbidden(
                    "APPROVAL_AUTH_TOKEN required for machine approval actions".into(),
                ))
            }
        }
        AuthPrincipal::LoopbackDev => Ok(()),
    }
}

pub fn require_user(principal: &AuthPrincipal) -> AppResult<(&str, &str, Role, &str)> {
    match principal {
        AuthPrincipal::User {
            user_id,
            email,
            role,
            session_id,
            ..
        } => Ok((user_id.as_str(), email.as_str(), *role, session_id.as_str())),
        _ => Err(AgamottoError::Unauthorized(
            "User session authentication required".into(),
        )),
    }
}
