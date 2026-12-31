use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Role {
    Administrator,
    SecurityOperator,
    ReadOnlyAuditor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Permission {
    DashboardRead,
    AgentsRead,
    AgentsWrite,
    SessionsRead,
    SessionsWrite,
    SourcesRead,
    SourcesWrite,
    FilesRead,
    FilesWrite,
    LineageRead,
    DecisionsRead,
    DecisionsEvaluate,
    ApprovalsRead,
    ApprovalsResolve,
    AuditRead,
    PoliciesRead,
    PoliciesWrite,
    IntegrationsRead,
    IntegrationsWrite,
    UsersRead,
    UsersManage,
    AuthSettingsManage,
    SessionsManageOwn,
    SessionsManageAll,
    WsSubscribe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AccountStatus {
    Active,
    Disabled,
}

/// Internal persisted user record inside redb.
/// NEVER serialize this struct directly into API responses or MongoDB sync!
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserRecord {
    pub user_id: String,
    pub email: String,
    pub display_name: String,
    pub password_hash: String,
    pub role: Role,
    pub status: AccountStatus,
    pub mfa_enabled: bool,
    /// AES-256-GCM encrypted base32 TOTP secret (never returned or synced).
    pub mfa_secret_enc: Option<String>,
    /// Temporary pending encrypted TOTP secret during enrollment before verification.
    pub mfa_pending_secret_enc: Option<String>,
    /// SHA-256 hashes (salted with user_id) of unused single-use recovery codes.
    #[serde(default)]
    pub recovery_code_hashes: Vec<String>,
    pub failed_login_attempts: u32,
    pub locked_until: Option<DateTime<Utc>>,
    pub last_login_at: Option<DateTime<Utc>>,
    pub last_login_ip: Option<String>,
    #[serde(default)]
    pub known_ips: Vec<String>,
    #[serde(default)]
    pub known_user_agents: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Safe public user representation exposed through REST APIs.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PublicUser {
    pub user_id: String,
    pub email: String,
    pub display_name: String,
    pub role: Role,
    pub permissions: Vec<Permission>,
    pub status: AccountStatus,
    pub mfa_enabled: bool,
    pub recovery_codes_remaining: usize,
    pub last_login_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Server-managed session persisted in redb, keyed strictly by `token_hash` (SHA-256 of opaque cookie value).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthSession {
    pub session_id: String,
    pub token_hash: String,
    pub user_id: String,
    pub role: Role,
    pub csrf_token: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub device_label: String,
    pub browser_label: String,
    pub mfa_verified: bool,
    pub step_up_verified_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub last_activity_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub revoked: bool,
    pub revoked_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SessionInfo {
    pub session_id: String,
    pub device_label: String,
    pub browser_label: String,
    pub ip_address: Option<String>,
    pub mfa_verified: bool,
    pub is_current: bool,
    pub created_at: DateTime<Utc>,
    pub last_activity_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

/// Short-lived challenge issued when password login succeeds for an MFA-enrolled user.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MfaChallenge {
    pub challenge_id: String,
    pub user_id: String,
    pub token_hash: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub attempts: u32,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub consumed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordResetRecord {
    pub reset_id: String,
    pub user_id: String,
    pub token_hash: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub consumed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasskeyCredentialRecord {
    pub passkey_id: String,
    pub user_id: String,
    pub label: String,
    /// Serialized `webauthn_rs::prelude::Passkey` JSON stored only in redb.
    pub credential_json: String,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub revoked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PublicPasskey {
    pub passkey_id: String,
    pub label: String,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasskeyChallenge {
    pub challenge_id: String,
    pub user_id: Option<String>,
    pub kind: String, // "register" | "login"
    pub state_json: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub consumed: bool,
}

/// Authenticated principal attached to request extensions.
#[derive(Debug, Clone)]
pub enum AuthPrincipal {
    User {
        user_id: String,
        email: String,
        role: Role,
        permissions: Vec<Permission>,
        session_id: String,
        csrf_token: String,
        mfa_enabled: bool,
        step_up_verified_at: Option<DateTime<Utc>>,
    },
    /// Machine-to-machine hook client authenticated via API_AUTH_TOKEN / APPROVAL_AUTH_TOKEN.
    Machine { can_approve: bool },
    /// Loopback dev mode when AUTH_ENABLED=false and ALLOW_UNAUTHENTICATED_LOOPBACK=true.
    LoopbackDev,
}

// ---- API Request / Response DTOs ----

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct RegisterUserRequest {
    pub email: String,
    pub password: String,
    pub display_name: String,
    /// Ignored unless called by an Administrator with UsersManage permission.
    pub role: Option<Role>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct LoginResponse {
    pub mfa_required: bool,
    pub mfa_challenge_token: Option<String>,
    pub csrf_token: Option<String>,
    pub user: Option<PublicUser>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AuthMeResponse {
    pub auth_enabled: bool,
    pub authenticated: bool,
    pub user: Option<PublicUser>,
    pub csrf_token: Option<String>,
    pub step_up_valid: bool,
    pub step_up_expires_at: Option<DateTime<Utc>>,
    pub passkeys_enabled: bool,
    pub allow_open_registration: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MfaEnrollResponse {
    pub manual_secret: String,
    pub otpauth_uri: String,
    pub qr_code_data_url: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct MfaVerifyRequest {
    /// Required during login MFA challenge completion; omit when confirming enrollment.
    pub challenge_token: Option<String>,
    pub code: String,
    /// Set true if submitting a single-use recovery code during login.
    #[serde(default)]
    pub is_recovery_code: bool,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct MfaDisableRequest {
    pub password: String,
    pub code: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct RecoveryCodesRequest {
    pub password: String,
    pub code: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RecoveryCodesResponse {
    /// Displayed once upon generation — never stored in plaintext.
    pub recovery_codes: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct PasswordChangeRequest {
    pub current_password: String,
    pub new_password: String,
    pub mfa_code: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ForgotPasswordRequest {
    pub email: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ForgotPasswordResponse {
    pub message: String,
    /// Exposed ONLY in non-production local development when no email provider is configured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dev_reset_token: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ResetPasswordRequest {
    pub token: String,
    pub new_password: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct StepUpRequest {
    pub password: String,
    pub mfa_code: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct StepUpResponse {
    pub verified: bool,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct UpdateRoleRequest {
    pub role: Role,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct UpdateAccountStatusRequest {
    pub status: AccountStatus,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct PasskeyRegisterStartRequest {
    pub label: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct PasskeyRegisterFinishRequest {
    pub challenge_id: String,
    pub label: String,
    pub credential: serde_json::Value,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct PasskeyLoginStartRequest {
    pub email: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct PasskeyLoginFinishRequest {
    pub challenge_id: String,
    pub credential: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PasskeyChallengeResponse {
    pub challenge_id: String,
    pub options: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct GenericMessageResponse {
    pub message: String,
}
