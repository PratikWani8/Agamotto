use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration as StdDuration, Instant};

use chrono::{DateTime, Duration, Utc};
use subtle::ConstantTimeEq;
use uuid::Uuid;
use webauthn_rs::prelude::Passkey;

use crate::auth::authorization::permissions_for_role;
use crate::auth::encryption::SecretCipher;
use crate::auth::mfa;
use crate::auth::models::{
    AccountStatus, AuthSession, ForgotPasswordResponse, MfaChallenge, MfaEnrollResponse,
    PasskeyChallenge, PasskeyCredentialRecord, PasswordResetRecord, PublicPasskey, PublicUser,
    Role, SessionInfo, UserRecord,
};
use crate::auth::passkeys::PasskeyService;
use crate::auth::password;
use crate::auth::recovery;
use crate::auth::sessions::{
    create_session_record, generate_opaque_token, hash_token, is_session_valid, to_session_info,
};
use crate::config::AuthConfig;
use crate::errors::{AgamottoError, AppResult};
use crate::models::AuditCategory;
use crate::security::audit::AuditService;
use crate::storage::LocalLedger;

const MAX_MFA_CHALLENGE_ATTEMPTS: u32 = 5;

#[derive(Clone)]
struct BucketCounter {
    started: Instant,
    count: u64,
}

#[derive(Clone)]
struct LoginRateLimiter {
    max_per_minute: u64,
    by_ip: Arc<Mutex<HashMap<String, BucketCounter>>>,
    by_account: Arc<Mutex<HashMap<String, BucketCounter>>>,
}

impl LoginRateLimiter {
    fn new(max_per_minute: u64) -> Self {
        Self {
            max_per_minute: max_per_minute.max(1),
            by_ip: Arc::new(Mutex::new(HashMap::new())),
            by_account: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    fn check_bucket(map_lock: &Mutex<HashMap<String, BucketCounter>>, key: &str, max: u64) -> bool {
        let now = Instant::now();
        let window = StdDuration::from_secs(60);
        let Ok(mut map) = map_lock.lock() else {
            return false;
        };
        if map.len() > 2048 {
            map.retain(|_, v| now.duration_since(v.started) < window);
        }
        let entry = map.entry(key.to_string()).or_insert(BucketCounter {
            started: now,
            count: 0,
        });
        if now.duration_since(entry.started) >= window {
            entry.started = now;
            entry.count = 1;
            return true;
        }
        if entry.count >= max {
            return false;
        }
        entry.count += 1;
        true
    }

    fn check(&self, ip: Option<&str>, email: &str) -> bool {
        let ip_key = ip.unwrap_or("unknown");
        let ip_ok = Self::check_bucket(&self.by_ip, ip_key, self.max_per_minute);
        let acct_key = email.trim().to_ascii_lowercase();
        let acct_ok = Self::check_bucket(&self.by_account, &acct_key, self.max_per_minute);
        ip_ok && acct_ok
    }
}

pub struct AuthService {
    pub config: AuthConfig,
    pub ledger: Arc<LocalLedger>,
    cipher: SecretCipher,
    passkeys: PasskeyService,
    login_limiter: LoginRateLimiter,
    policy_version: String,
}

pub struct LoginResult {
    pub mfa_required: bool,
    pub mfa_challenge_token: Option<String>,
    pub raw_session_token: Option<String>,
    pub session: Option<AuthSession>,
    pub user: Option<PublicUser>,
}

impl AuthService {
    pub fn new(config: AuthConfig, ledger: Arc<LocalLedger>, policy_version: String) -> Self {
        let cipher = SecretCipher::from_optional_or_ephemeral(config.encryption_key);
        let passkeys = PasskeyService::from_config(&config);
        let login_limiter = LoginRateLimiter::new(config.auth_rate_limit_per_minute);
        Self {
            config,
            ledger,
            cipher,
            passkeys,
            login_limiter,
            policy_version,
        }
    }

    pub fn passkeys_enabled(&self) -> bool {
        self.passkeys.is_enabled()
    }

    /// Controlled bootstrap of initial administrator account from env vars when no users exist yet.
    pub fn bootstrap_initial_admin(&self) -> AppResult<()> {
        let (Some(ref email), Some(ref pwd)) = (
            &self.config.initial_admin_email,
            &self.config.initial_admin_password,
        ) else {
            return Ok(());
        };
        if !self.ledger.list_users()?.is_empty() {
            return Ok(());
        }
        let _ = self.create_user_internal(
            email,
            pwd,
            &self.config.initial_admin_name,
            Role::Administrator,
            None,
        )?;
        tracing::info!(email = %email.trim().to_ascii_lowercase(), "provisioned initial administrator account");
        Ok(())
    }

    pub fn to_public_user(user: &UserRecord) -> PublicUser {
        PublicUser {
            user_id: user.user_id.clone(),
            email: user.email.clone(),
            display_name: user.display_name.clone(),
            role: user.role,
            permissions: permissions_for_role(user.role),
            status: user.status,
            mfa_enabled: user.mfa_enabled,
            recovery_codes_remaining: user.recovery_code_hashes.len(),
            last_login_at: user.last_login_at,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }

    pub fn register_user(
        &self,
        email: &str,
        raw_password: &str,
        display_name: &str,
        requested_role: Option<Role>,
        is_admin_caller: bool,
        ip: Option<&str>,
    ) -> AppResult<PublicUser> {
        // Prevent privilege escalation: non-admins can never assign Administrator or choose elevated roles.
        let existing_count = self.ledger.list_users()?.len();
        let role = if is_admin_caller {
            requested_role.unwrap_or(Role::SecurityOperator)
        } else if existing_count == 0 {
            // In local development open-registration bootstrap, first account becomes Administrator.
            Role::Administrator
        } else {
            Role::ReadOnlyAuditor
        };

        let user = self.create_user_internal(email, raw_password, display_name, role, ip)?;
        Ok(Self::to_public_user(&user))
    }

    fn create_user_internal(
        &self,
        email: &str,
        raw_password: &str,
        display_name: &str,
        role: Role,
        ip: Option<&str>,
    ) -> AppResult<UserRecord> {
        let clean_email = normalize_and_validate_email(email)?;
        let clean_name = display_name.trim();
        if clean_name.is_empty() || clean_name.len() > 100 {
            return Err(AgamottoError::Validation(
                "Display name must be between 1 and 100 characters".into(),
            ));
        }

        let _ = password::validate_password(raw_password, Some(&clean_email))?;
        let password_hash = password::hash_password(raw_password)?;
        let now = Utc::now();

        let user = UserRecord {
            user_id: format!("usr_{}", Uuid::new_v4().simple()),
            email: clean_email.clone(),
            display_name: clean_name.to_string(),
            password_hash,
            role,
            status: AccountStatus::Active,
            mfa_enabled: false,
            mfa_secret_enc: None,
            mfa_pending_secret_enc: None,
            recovery_code_hashes: Vec::new(),
            failed_login_attempts: 0,
            locked_until: None,
            last_login_at: None,
            last_login_ip: None,
            known_ips: Vec::new(),
            known_user_agents: Vec::new(),
            created_at: now,
            updated_at: now,
        };
        self.ledger.insert_user_unique(&user)?;

        self.audit(
            "auth.user.created",
            Some(&user.user_id),
            None,
            format!(
                "Account created for {} with role {:?}",
                user.email, user.role
            ),
            serde_json::json!({ "role": user.role, "ip": ip }),
        );

        Ok(user)
    }

    pub fn login(
        &self,
        email: &str,
        raw_password: &str,
        ip: Option<String>,
        user_agent: Option<String>,
    ) -> AppResult<LoginResult> {
        let clean_email = email.trim().to_ascii_lowercase();
        if !self.login_limiter.check(ip.as_deref(), &clean_email) {
            self.audit(
                "auth.login.rate_limited",
                None,
                None,
                "Login attempt blocked by rate limiter".to_string(),
                serde_json::json!({ "ip": ip }),
            );
            return Err(AgamottoError::RateLimited(
                "Too many authentication attempts. Please wait and try again.".into(),
            ));
        }

        let Some(mut user) = self.ledger.get_user_by_email(&clean_email)? else {
            // Equalize timing to resist user enumeration.
            password::dummy_verify(raw_password);
            self.audit(
                "auth.login.failed",
                None,
                None,
                "Failed login attempt".to_string(),
                serde_json::json!({ "reason": "invalid_credentials", "ip": ip }),
            );
            return Err(AgamottoError::Unauthorized(
                "Invalid email or password".into(),
            ));
        };

        let now = Utc::now();

        // Check temporary lockout (never permanent).
        if let Some(locked_until) = user.locked_until {
            if now < locked_until {
                self.audit(
                    "auth.login.locked",
                    Some(&user.user_id),
                    None,
                    "Login attempt on temporarily locked account".to_string(),
                    serde_json::json!({ "ip": ip }),
                );
                return Err(AgamottoError::Unauthorized(
                    "Invalid email or password".into(),
                ));
            }
            // Lock expired cleanly; allow fresh attempt.
            user.locked_until = None;
            user.failed_login_attempts = 0;
        }

        if user.status != AccountStatus::Active {
            password::dummy_verify(raw_password);
            self.audit(
                "auth.login.failed",
                Some(&user.user_id),
                None,
                "Login rejected for disabled account".to_string(),
                serde_json::json!({ "ip": ip }),
            );
            return Err(AgamottoError::Unauthorized(
                "Invalid email or password".into(),
            ));
        }

        if !password::verify_password(raw_password, &user.password_hash) {
            user.failed_login_attempts += 1;
            if user.failed_login_attempts >= self.config.login_max_attempts {
                user.locked_until =
                    Some(now + Duration::seconds(self.config.login_lockout_seconds));
                self.audit(
                    "auth.account.locked",
                    Some(&user.user_id),
                    None,
                    "Account temporarily locked after repeated failed login attempts".to_string(),
                    serde_json::json!({
                        "attempts": user.failed_login_attempts,
                        "lockout_seconds": self.config.login_lockout_seconds,
                        "ip": ip
                    }),
                );
            } else {
                self.audit(
                    "auth.login.failed",
                    Some(&user.user_id),
                    None,
                    "Failed login attempt".to_string(),
                    serde_json::json!({
                        "attempts": user.failed_login_attempts,
                        "ip": ip
                    }),
                );
            }
            user.updated_at = now;
            self.ledger.update_user(&user)?;
            return Err(AgamottoError::Unauthorized(
                "Invalid email or password".into(),
            ));
        }

        // Credentials verified! Reset failed counter.
        user.failed_login_attempts = 0;
        user.locked_until = None;
        user.updated_at = now;
        self.ledger.update_user(&user)?;

        // If MFA is enabled, issue a short-lived MFA challenge rather than a session cookie.
        if user.mfa_enabled {
            let raw_challenge = generate_opaque_token();
            let challenge = MfaChallenge {
                challenge_id: format!("mfa_{}", Uuid::new_v4().simple()),
                user_id: user.user_id.clone(),
                token_hash: hash_token(&raw_challenge),
                ip_address: ip,
                user_agent,
                attempts: 0,
                created_at: now,
                expires_at: now + Duration::seconds(self.config.mfa_challenge_ttl_seconds),
                consumed: false,
            };
            self.ledger.upsert_mfa_challenge(&challenge)?;
            return Ok(LoginResult {
                mfa_required: true,
                mfa_challenge_token: Some(raw_challenge),
                raw_session_token: None,
                session: None,
                user: None,
            });
        }

        let (raw_token, session) = self.finalize_login(&mut user, ip, user_agent, false)?;
        Ok(LoginResult {
            mfa_required: false,
            mfa_challenge_token: None,
            raw_session_token: Some(raw_token),
            session: Some(session),
            user: Some(Self::to_public_user(&user)),
        })
    }

    pub fn verify_login_mfa(
        &self,
        raw_challenge_token: &str,
        code: &str,
        is_recovery_code: bool,
        ip: Option<String>,
        user_agent: Option<String>,
    ) -> AppResult<(String, AuthSession, PublicUser)> {
        let now = Utc::now();
        let token_hash = hash_token(raw_challenge_token.trim());
        let mut challenge = self.ledger.get_mfa_challenge(&token_hash)?.ok_or_else(|| {
            AgamottoError::Unauthorized("Invalid or expired MFA challenge".into())
        })?;

        if challenge.consumed || now >= challenge.expires_at {
            return Err(AgamottoError::Unauthorized(
                "Invalid or expired MFA challenge".into(),
            ));
        }

        if challenge.attempts >= MAX_MFA_CHALLENGE_ATTEMPTS {
            challenge.consumed = true;
            self.ledger.upsert_mfa_challenge(&challenge)?;
            return Err(AgamottoError::Unauthorized(
                "MFA challenge invalidated after too many attempts".into(),
            ));
        }

        let mut user = self
            .ledger
            .get_user(&challenge.user_id)?
            .ok_or_else(|| AgamottoError::Unauthorized("Invalid MFA challenge".into()))?;

        let verified = if is_recovery_code {
            if let Some(idx) = recovery::find_matching_recovery_code(
                &user.user_id,
                code,
                &user.recovery_code_hashes,
            ) {
                user.recovery_code_hashes.remove(idx);
                self.ledger.update_user(&user)?;
                self.audit(
                    "auth.recovery_code.used",
                    Some(&user.user_id),
                    None,
                    "Single-use MFA recovery code consumed".to_string(),
                    serde_json::json!({
                        "remaining": user.recovery_code_hashes.len(),
                        "ip": ip
                    }),
                );
                true
            } else {
                false
            }
        } else {
            self.verify_user_totp(&user, code)?
        };

        if !verified {
            challenge.attempts += 1;
            self.ledger.upsert_mfa_challenge(&challenge)?;
            self.audit(
                "auth.mfa.failed",
                Some(&user.user_id),
                None,
                "Failed MFA verification attempt".to_string(),
                serde_json::json!({ "is_recovery_code": is_recovery_code, "ip": ip }),
            );
            return Err(AgamottoError::Unauthorized(
                "Invalid verification code".into(),
            ));
        }

        challenge.consumed = true;
        self.ledger.upsert_mfa_challenge(&challenge)?;

        let (raw_token, session) = self.finalize_login(
            &mut user,
            ip.or(challenge.ip_address),
            user_agent.or(challenge.user_agent),
            true,
        )?;
        Ok((raw_token, session, Self::to_public_user(&user)))
    }

    fn finalize_login(
        &self,
        user: &mut UserRecord,
        ip: Option<String>,
        user_agent: Option<String>,
        mfa_verified: bool,
    ) -> AppResult<(String, AuthSession)> {
        let now = Utc::now();

        // Suspicious login detection: note new IP or browser agent.
        let mut suspicious_signals = Vec::new();
        if let Some(ref addr) = ip {
            if !user.known_ips.is_empty() && !user.known_ips.contains(addr) {
                suspicious_signals.push("new_ip");
            }
            if !user.known_ips.contains(addr) {
                user.known_ips.push(addr.clone());
                if user.known_ips.len() > 20 {
                    user.known_ips.remove(0);
                }
            }
        }
        if let Some(ref ua) = user_agent {
            if !user.known_user_agents.is_empty() && !user.known_user_agents.contains(ua) {
                suspicious_signals.push("new_user_agent");
            }
            if !user.known_user_agents.contains(ua) {
                user.known_user_agents.push(ua.clone());
                if user.known_user_agents.len() > 20 {
                    user.known_user_agents.remove(0);
                }
            }
        }

        user.last_login_at = Some(now);
        user.last_login_ip = ip.clone();
        user.updated_at = now;
        self.ledger.update_user(user)?;

        let (raw_token, session) = create_session_record(
            &user.user_id,
            user.role,
            ip.clone(),
            user_agent,
            mfa_verified,
            Some(now), // Fresh login satisfies initial step-up window.
            &self.config,
        );
        self.ledger.upsert_auth_session(&session)?;

        self.audit(
            "auth.login.succeeded",
            Some(&user.user_id),
            Some(&session.session_id),
            format!("Successful login for {}", user.email),
            serde_json::json!({ "mfa_verified": mfa_verified, "ip": ip }),
        );

        if !suspicious_signals.is_empty() {
            self.audit(
                "auth.login.suspicious",
                Some(&user.user_id),
                Some(&session.session_id),
                "Login detected from unfamiliar device or IP address".to_string(),
                serde_json::json!({ "signals": suspicious_signals, "ip": ip }),
            );
        }

        Ok((raw_token, session))
    }

    pub fn resolve_session(
        &self,
        raw_cookie_token: &str,
    ) -> AppResult<Option<(AuthSession, UserRecord)>> {
        let token_hash = hash_token(raw_cookie_token);
        let Some(mut session) = self.ledger.get_auth_session_by_token_hash(&token_hash)? else {
            return Ok(None);
        };
        let now = Utc::now();
        if !is_session_valid(&session, now, self.config.session_idle_timeout_seconds) {
            if !session.revoked {
                let _ = self.ledger.revoke_auth_session(&session.session_id, now);
            }
            return Ok(None);
        }
        let Some(user) = self.ledger.get_user(&session.user_id)? else {
            return Ok(None);
        };
        if user.status != AccountStatus::Active {
            let _ = self.ledger.revoke_auth_session(&session.session_id, now);
            return Ok(None);
        }

        // Update sliding idle activity timestamp.
        if (now - session.last_activity_at).num_seconds() >= 15 {
            session.last_activity_at = now;
            session.role = user.role;
            let _ = self.ledger.upsert_auth_session(&session);
        }
        Ok(Some((session, user)))
    }

    pub fn logout(&self, session_id: &str, user_id: &str) -> AppResult<()> {
        let _ = self.ledger.revoke_auth_session(session_id, Utc::now())?;
        self.audit(
            "auth.logout",
            Some(user_id),
            Some(session_id),
            "User logged out of current session".to_string(),
            serde_json::json!({}),
        );
        Ok(())
    }

    pub fn logout_all(&self, user_id: &str, current_session_id: &str) -> AppResult<usize> {
        let count = self
            .ledger
            .revoke_all_user_sessions(user_id, None, Utc::now())?;
        self.audit(
            "auth.logout_all",
            Some(user_id),
            Some(current_session_id),
            format!("Revoked all {count} active session(s)"),
            serde_json::json!({ "revoked_count": count }),
        );
        Ok(count)
    }

    pub fn list_user_sessions(
        &self,
        user_id: &str,
        current_session_id: &str,
    ) -> AppResult<Vec<SessionInfo>> {
        let now = Utc::now();
        let sessions = self.ledger.list_auth_sessions_for_user(user_id)?;
        Ok(sessions
            .into_iter()
            .filter(|s| is_session_valid(s, now, self.config.session_idle_timeout_seconds))
            .map(|s| to_session_info(&s, current_session_id))
            .collect())
    }

    pub fn revoke_user_session(
        &self,
        user_id: &str,
        target_session_id: &str,
        is_admin: bool,
    ) -> AppResult<()> {
        let target = self
            .ledger
            .get_auth_session(target_session_id)?
            .ok_or_else(|| AgamottoError::NotFound("Session not found".into()))?;
        if target.user_id != user_id && !is_admin {
            return Err(AgamottoError::Forbidden(
                "Cannot revoke another user's session".into(),
            ));
        }
        let _ = self
            .ledger
            .revoke_auth_session(target_session_id, Utc::now())?;
        self.audit(
            "auth.session.revoked",
            Some(user_id),
            Some(target_session_id),
            "Active session revoked".to_string(),
            serde_json::json!({ "target_user_id": target.user_id }),
        );
        Ok(())
    }

    // ---- MFA Enrollment, Confirmation, Disablement & Recovery Codes ----
    pub fn enroll_mfa(&self, user_id: &str) -> AppResult<MfaEnrollResponse> {
        let mut user = self
            .ledger
            .get_user(user_id)?
            .ok_or_else(|| AgamottoError::NotFound("User not found".into()))?;
        let data = mfa::generate_enrollment(&self.config.mfa_issuer, &user.email)?;
        let enc = self.cipher.encrypt(&data.manual_secret_base32)?;
        user.mfa_pending_secret_enc = Some(enc);
        user.updated_at = Utc::now();
        self.ledger.update_user(&user)?;
        Ok(MfaEnrollResponse {
            manual_secret: data.manual_secret_base32,
            otpauth_uri: data.otpauth_uri,
            qr_code_data_url: data.qr_code_data_url,
        })
    }

    pub fn confirm_mfa_enrollment(&self, user_id: &str, code: &str) -> AppResult<Vec<String>> {
        let mut user = self
            .ledger
            .get_user(user_id)?
            .ok_or_else(|| AgamottoError::NotFound("User not found".into()))?;
        let pending_enc = user.mfa_pending_secret_enc.clone().ok_or_else(|| {
            AgamottoError::Validation(
                "No pending MFA enrollment found. Call /mfa/enroll first.".into(),
            )
        })?;
        let secret = self.cipher.decrypt(&pending_enc)?;
        if !mfa::verify_code(&secret, code, &self.config.mfa_issuer, &user.email) {
            return Err(AgamottoError::Unauthorized(
                "Invalid TOTP verification code".into(),
            ));
        }

        let (plain_codes, hashes) = recovery::generate_recovery_codes(&user.user_id);
        user.mfa_secret_enc = Some(pending_enc);
        user.mfa_pending_secret_enc = None;
        user.mfa_enabled = true;
        user.recovery_code_hashes = hashes;
        user.updated_at = Utc::now();
        self.ledger.update_user(&user)?;

        self.audit(
            "auth.mfa.enrolled",
            Some(&user.user_id),
            None,
            "TOTP MFA enrolled and recovery codes generated".to_string(),
            serde_json::json!({ "recovery_codes_count": plain_codes.len() }),
        );
        Ok(plain_codes)
    }

    pub fn disable_mfa(&self, user_id: &str, raw_password: &str, code: &str) -> AppResult<()> {
        let mut user = self
            .ledger
            .get_user(user_id)?
            .ok_or_else(|| AgamottoError::NotFound("User not found".into()))?;
        if !password::verify_password(raw_password, &user.password_hash) {
            return Err(AgamottoError::Unauthorized("Invalid credentials".into()));
        }
        if !user.mfa_enabled {
            return Err(AgamottoError::Validation(
                "MFA is not enabled on this account".into(),
            ));
        }
        if !self.verify_user_totp(&user, code)? {
            return Err(AgamottoError::Unauthorized(
                "Invalid MFA verification code".into(),
            ));
        }
        user.mfa_enabled = false;
        user.mfa_secret_enc = None;
        user.mfa_pending_secret_enc = None;
        user.recovery_code_hashes.clear();
        user.updated_at = Utc::now();
        self.ledger.update_user(&user)?;

        self.audit(
            "auth.mfa.disabled",
            Some(&user.user_id),
            None,
            "TOTP MFA disabled after password and MFA verification".to_string(),
            serde_json::json!({}),
        );
        Ok(())
    }

    pub fn regenerate_recovery_codes(
        &self,
        user_id: &str,
        raw_password: &str,
        code: Option<&str>,
    ) -> AppResult<Vec<String>> {
        let mut user = self
            .ledger
            .get_user(user_id)?
            .ok_or_else(|| AgamottoError::NotFound("User not found".into()))?;
        if !password::verify_password(raw_password, &user.password_hash) {
            return Err(AgamottoError::Unauthorized("Invalid credentials".into()));
        }
        if user.mfa_enabled {
            let mfa_code = code.ok_or_else(|| {
                AgamottoError::Unauthorized(
                    "MFA code is required to regenerate recovery codes".into(),
                )
            })?;
            if !self.verify_user_totp(&user, mfa_code)? {
                return Err(AgamottoError::Unauthorized(
                    "Invalid MFA verification code".into(),
                ));
            }
        }
        let (plain_codes, hashes) = recovery::generate_recovery_codes(&user.user_id);
        user.recovery_code_hashes = hashes;
        user.updated_at = Utc::now();
        self.ledger.update_user(&user)?;

        self.audit(
            "auth.recovery_codes.regenerated",
            Some(&user.user_id),
            None,
            "MFA recovery codes regenerated".to_string(),
            serde_json::json!({ "count": plain_codes.len() }),
        );
        Ok(plain_codes)
    }

    fn verify_user_totp(&self, user: &UserRecord, code: &str) -> AppResult<bool> {
        let Some(ref enc) = user.mfa_secret_enc else {
            return Ok(false);
        };
        let secret = self.cipher.decrypt(enc)?;
        Ok(mfa::verify_code(
            &secret,
            code,
            &self.config.mfa_issuer,
            &user.email,
        ))
    }

    // ---- Step-Up Authentication ----
    pub fn step_up(
        &self,
        user_id: &str,
        session_id: &str,
        raw_password: &str,
        mfa_code: Option<&str>,
    ) -> AppResult<DateTime<Utc>> {
        let user = self
            .ledger
            .get_user(user_id)?
            .ok_or_else(|| AgamottoError::NotFound("User not found".into()))?;
        if !password::verify_password(raw_password, &user.password_hash) {
            self.audit(
                "auth.step_up.failed",
                Some(user_id),
                Some(session_id),
                "Step-up password verification failed".to_string(),
                serde_json::json!({}),
            );
            return Err(AgamottoError::Unauthorized("Invalid credentials".into()));
        }
        if user.mfa_enabled {
            let code = mfa_code.ok_or_else(|| {
                AgamottoError::Unauthorized(
                    "MFA code is required for step-up authentication".into(),
                )
            })?;
            if !self.verify_user_totp(&user, code)? {
                self.audit(
                    "auth.step_up.failed",
                    Some(user_id),
                    Some(session_id),
                    "Step-up MFA verification failed".to_string(),
                    serde_json::json!({}),
                );
                return Err(AgamottoError::Unauthorized(
                    "Invalid MFA verification code".into(),
                ));
            }
        }
        let mut session = self
            .ledger
            .get_auth_session(session_id)?
            .ok_or_else(|| AgamottoError::Unauthorized("Session not found".into()))?;
        let now = Utc::now();
        session.step_up_verified_at = Some(now);
        session.last_activity_at = now;
        self.ledger.upsert_auth_session(&session)?;

        let expires_at = now + Duration::seconds(self.config.step_up_ttl_seconds);
        self.audit(
            "auth.step_up.succeeded",
            Some(user_id),
            Some(session_id),
            "Step-up authentication verified".to_string(),
            serde_json::json!({ "expires_at": expires_at }),
        );
        Ok(expires_at)
    }

    // ---- Password Change & Reset ----
    pub fn change_password(
        &self,
        user_id: &str,
        current_session_id: &str,
        current_password: &str,
        new_password: &str,
        mfa_code: Option<&str>,
    ) -> AppResult<(String, AuthSession)> {
        let mut user = self
            .ledger
            .get_user(user_id)?
            .ok_or_else(|| AgamottoError::NotFound("User not found".into()))?;
        if !password::verify_password(current_password, &user.password_hash) {
            return Err(AgamottoError::Unauthorized(
                "Current password is incorrect".into(),
            ));
        }
        if user.mfa_enabled {
            let code = mfa_code.ok_or_else(|| {
                AgamottoError::Unauthorized("MFA code is required to change password".into())
            })?;
            if !self.verify_user_totp(&user, code)? {
                return Err(AgamottoError::Unauthorized(
                    "Invalid MFA verification code".into(),
                ));
            }
        }
        if password::verify_password(new_password, &user.password_hash) {
            return Err(AgamottoError::Validation(
                "New password must differ from current password".into(),
            ));
        }
        let _ = password::validate_password(new_password, Some(&user.email))?;
        user.password_hash = password::hash_password(new_password)?;
        user.updated_at = Utc::now();
        self.ledger.update_user(&user)?;

        // Revoke all existing sessions & rotate to a brand-new session.
        let _ = self
            .ledger
            .revoke_all_user_sessions(user_id, None, Utc::now())?;
        let (raw_token, new_session) = create_session_record(
            &user.user_id,
            user.role,
            None,
            None,
            user.mfa_enabled,
            Some(Utc::now()),
            &self.config,
        );
        self.ledger.upsert_auth_session(&new_session)?;

        self.audit(
            "auth.password.changed",
            Some(user_id),
            Some(current_session_id),
            "Password changed and all prior sessions revoked".to_string(),
            serde_json::json!({}),
        );
        Ok((raw_token, new_session))
    }

    pub fn forgot_password(&self, email: &str) -> AppResult<ForgotPasswordResponse> {
        let generic_msg =
            "If an account matches that email, a password reset link has been issued.".to_string();
        let clean_email = email.trim().to_ascii_lowercase();
        let Some(user) = self.ledger.get_user_by_email(&clean_email)? else {
            return Ok(ForgotPasswordResponse {
                message: generic_msg,
                dev_reset_token: None,
            });
        };

        let raw_token = generate_opaque_token();
        let now = Utc::now();
        let record = PasswordResetRecord {
            reset_id: format!("rst_{}", Uuid::new_v4().simple()),
            user_id: user.user_id.clone(),
            token_hash: hash_token(&raw_token),
            created_at: now,
            expires_at: now + Duration::seconds(self.config.password_reset_ttl_seconds),
            consumed: false,
        };
        self.ledger.upsert_password_reset(&record)?;

        self.audit(
            "auth.password.reset_requested",
            Some(&user.user_id),
            None,
            "Password reset token issued".to_string(),
            serde_json::json!({ "expires_at": record.expires_at }),
        );

        // Expose token ONLY in non-production local dev (no SMTP server configured).
        let dev_token = if self.config.is_production {
            None
        } else {
            Some(raw_token)
        };
        Ok(ForgotPasswordResponse {
            message: generic_msg,
            dev_reset_token: dev_token,
        })
    }

    pub fn reset_password(&self, raw_token: &str, new_password: &str) -> AppResult<()> {
        let now = Utc::now();
        let token_hash = hash_token(raw_token.trim());
        let mut record = self
            .ledger
            .get_password_reset(&token_hash)?
            .ok_or_else(|| AgamottoError::Unauthorized("Invalid or expired reset token".into()))?;
        if record.consumed || now >= record.expires_at {
            return Err(AgamottoError::Unauthorized(
                "Invalid or expired reset token".into(),
            ));
        }
        let mut user = self
            .ledger
            .get_user(&record.user_id)?
            .ok_or_else(|| AgamottoError::Unauthorized("Invalid reset token".into()))?;

        let _ = password::validate_password(new_password, Some(&user.email))?;
        user.password_hash = password::hash_password(new_password)?;
        user.failed_login_attempts = 0;
        user.locked_until = None;
        user.updated_at = now;
        self.ledger.update_user(&user)?;

        record.consumed = true;
        self.ledger.upsert_password_reset(&record)?;
        let _ = self
            .ledger
            .revoke_all_user_sessions(&user.user_id, None, now)?;

        self.audit(
            "auth.password.reset_completed",
            Some(&user.user_id),
            None,
            "Password reset completed and all active sessions revoked".to_string(),
            serde_json::json!({}),
        );
        Ok(())
    }

    // ---- Passkeys ----
    pub fn start_passkey_register(&self, user_id: &str) -> AppResult<(String, serde_json::Value)> {
        let user = self
            .ledger
            .get_user(user_id)?
            .ok_or_else(|| AgamottoError::NotFound("User not found".into()))?;
        let existing: Vec<Passkey> = self
            .ledger
            .list_passkeys_for_user(user_id)?
            .into_iter()
            .filter_map(|r| serde_json::from_str::<Passkey>(&r.credential_json).ok())
            .collect();

        let (options, state_json) = self.passkeys.start_registration(
            &user.user_id,
            &user.email,
            &user.display_name,
            &existing,
        )?;
        let now = Utc::now();
        let challenge_id = format!("pkc_{}", Uuid::new_v4().simple());
        self.ledger.upsert_passkey_challenge(&PasskeyChallenge {
            challenge_id: challenge_id.clone(),
            user_id: Some(user.user_id),
            kind: "register".into(),
            state_json,
            created_at: now,
            expires_at: now + Duration::seconds(300),
            consumed: false,
        })?;
        Ok((challenge_id, options))
    }

    pub fn finish_passkey_register(
        &self,
        user_id: &str,
        challenge_id: &str,
        label: &str,
        credential_json: &serde_json::Value,
    ) -> AppResult<PublicPasskey> {
        let now = Utc::now();
        let mut ch = self
            .ledger
            .get_passkey_challenge(challenge_id)?
            .ok_or_else(|| AgamottoError::Unauthorized("Invalid passkey challenge".into()))?;
        if ch.consumed
            || ch.kind != "register"
            || ch.user_id.as_deref() != Some(user_id)
            || now >= ch.expires_at
        {
            return Err(AgamottoError::Unauthorized(
                "Invalid or expired passkey challenge".into(),
            ));
        }
        let passkey = self
            .passkeys
            .finish_registration(credential_json, &ch.state_json)?;
        ch.consumed = true;
        self.ledger.upsert_passkey_challenge(&ch)?;

        let clean_label = if label.trim().is_empty() {
            "Passkey".to_string()
        } else {
            label.trim().chars().take(64).collect()
        };
        let record = PasskeyCredentialRecord {
            passkey_id: format!("pk_{}", Uuid::new_v4().simple()),
            user_id: user_id.to_string(),
            label: clean_label.clone(),
            credential_json: serde_json::to_string(&passkey)
                .map_err(|e| AgamottoError::Internal(format!("Passkey serialize error: {e}")))?,
            created_at: now,
            last_used_at: None,
            revoked: false,
        };
        self.ledger.upsert_passkey(&record)?;
        self.audit(
            "auth.passkey.registered",
            Some(user_id),
            None,
            format!("Passkey '{}' registered", clean_label),
            serde_json::json!({ "passkey_id": record.passkey_id }),
        );
        Ok(PublicPasskey {
            passkey_id: record.passkey_id,
            label: record.label,
            created_at: record.created_at,
            last_used_at: None,
        })
    }

    pub fn start_passkey_login(&self, email: &str) -> AppResult<(String, serde_json::Value)> {
        let user = self
            .ledger
            .get_user_by_email(email)?
            .ok_or_else(|| AgamottoError::Unauthorized("Invalid passkey login request".into()))?;
        let records = self.ledger.list_passkeys_for_user(&user.user_id)?;
        let creds: Vec<Passkey> = records
            .iter()
            .filter_map(|r| serde_json::from_str::<Passkey>(&r.credential_json).ok())
            .collect();
        let (options, state_json) = self.passkeys.start_authentication(&creds)?;
        let now = Utc::now();
        let challenge_id = format!("pkc_{}", Uuid::new_v4().simple());
        self.ledger.upsert_passkey_challenge(&PasskeyChallenge {
            challenge_id: challenge_id.clone(),
            user_id: Some(user.user_id),
            kind: "login".into(),
            state_json,
            created_at: now,
            expires_at: now + Duration::seconds(300),
            consumed: false,
        })?;
        Ok((challenge_id, options))
    }

    pub fn finish_passkey_login(
        &self,
        challenge_id: &str,
        credential_json: &serde_json::Value,
        ip: Option<String>,
        user_agent: Option<String>,
    ) -> AppResult<(String, AuthSession, PublicUser)> {
        let now = Utc::now();
        let mut ch = self
            .ledger
            .get_passkey_challenge(challenge_id)?
            .ok_or_else(|| AgamottoError::Unauthorized("Invalid passkey challenge".into()))?;
        if ch.consumed || ch.kind != "login" || now >= ch.expires_at {
            return Err(AgamottoError::Unauthorized(
                "Invalid or expired passkey challenge".into(),
            ));
        }
        let user_id = ch
            .user_id
            .clone()
            .ok_or_else(|| AgamottoError::Unauthorized("Invalid passkey challenge".into()))?;
        let auth_result = self
            .passkeys
            .finish_authentication(credential_json, &ch.state_json)?;
        ch.consumed = true;
        self.ledger.upsert_passkey_challenge(&ch)?;

        // Update passkey signature counter.
        let mut user_passkeys = self.ledger.list_passkeys_for_user(&user_id)?;
        for rec in &mut user_passkeys {
            if let Ok(mut pk) = serde_json::from_str::<Passkey>(&rec.credential_json) {
                if pk.cred_id() == auth_result.cred_id() {
                    pk.update_credential(&auth_result);
                    rec.credential_json =
                        serde_json::to_string(&pk).unwrap_or_else(|_| rec.credential_json.clone());
                    rec.last_used_at = Some(now);
                    let _ = self.ledger.upsert_passkey(rec);
                    break;
                }
            }
        }

        let mut user = self
            .ledger
            .get_user(&user_id)?
            .ok_or_else(|| AgamottoError::Unauthorized("Account not found".into()))?;
        if user.status != AccountStatus::Active {
            return Err(AgamottoError::Unauthorized("Account is disabled".into()));
        }

        let (raw_token, session) = self.finalize_login(&mut user, ip, user_agent, true)?;
        Ok((raw_token, session, Self::to_public_user(&user)))
    }

    pub fn list_passkeys(&self, user_id: &str) -> AppResult<Vec<PublicPasskey>> {
        Ok(self
            .ledger
            .list_passkeys_for_user(user_id)?
            .into_iter()
            .map(|r| PublicPasskey {
                passkey_id: r.passkey_id,
                label: r.label,
                created_at: r.created_at,
                last_used_at: r.last_used_at,
            })
            .collect())
    }

    pub fn revoke_passkey(&self, user_id: &str, passkey_id: &str) -> AppResult<()> {
        let mut rec = self
            .ledger
            .get_passkey(passkey_id)?
            .ok_or_else(|| AgamottoError::NotFound("Passkey not found".into()))?;
        if rec.user_id != user_id {
            return Err(AgamottoError::Forbidden(
                "Cannot revoke another user's passkey".into(),
            ));
        }
        rec.revoked = true;
        self.ledger.upsert_passkey(&rec)?;
        self.audit(
            "auth.passkey.revoked",
            Some(user_id),
            None,
            format!("Passkey '{}' revoked", rec.label),
            serde_json::json!({ "passkey_id": passkey_id }),
        );
        Ok(())
    }

    // ---- Admin User Management ----
    pub fn list_users(&self) -> AppResult<Vec<PublicUser>> {
        Ok(self
            .ledger
            .list_users()?
            .iter()
            .map(Self::to_public_user)
            .collect())
    }

    pub fn update_user_role(
        &self,
        actor_user_id: &str,
        target_user_id: &str,
        new_role: Role,
    ) -> AppResult<PublicUser> {
        if actor_user_id == target_user_id {
            return Err(AgamottoError::Forbidden(
                "Administrators cannot modify their own role".into(),
            ));
        }
        let mut target = self
            .ledger
            .get_user(target_user_id)?
            .ok_or_else(|| AgamottoError::NotFound("User not found".into()))?;
        let old_role = target.role;

        if old_role == Role::Administrator && new_role != Role::Administrator {
            let active_admins = self
                .ledger
                .list_users()?
                .into_iter()
                .filter(|u| u.role == Role::Administrator && u.status == AccountStatus::Active)
                .count();
            if active_admins <= 1 {
                return Err(AgamottoError::Forbidden(
                    "Cannot demote the last active Administrator".into(),
                ));
            }
        }

        target.role = new_role;
        target.updated_at = Utc::now();
        self.ledger.update_user(&target)?;

        // Rotate/revoke target user's sessions on privilege change.
        let _ = self
            .ledger
            .revoke_all_user_sessions(target_user_id, None, Utc::now())?;

        self.audit(
            "auth.role.changed",
            Some(actor_user_id),
            None,
            format!(
                "Role for {} changed from {:?} to {:?}",
                target.email, old_role, new_role
            ),
            serde_json::json!({
                "target_user_id": target_user_id,
                "old_role": old_role,
                "new_role": new_role
            }),
        );
        Ok(Self::to_public_user(&target))
    }

    pub fn update_user_status(
        &self,
        actor_user_id: &str,
        target_user_id: &str,
        status: AccountStatus,
    ) -> AppResult<PublicUser> {
        if actor_user_id == target_user_id && status == AccountStatus::Disabled {
            return Err(AgamottoError::Forbidden(
                "Cannot disable your own administrator account".into(),
            ));
        }
        let mut target = self
            .ledger
            .get_user(target_user_id)?
            .ok_or_else(|| AgamottoError::NotFound("User not found".into()))?;
        target.status = status;
        target.updated_at = Utc::now();
        self.ledger.update_user(&target)?;

        if status == AccountStatus::Disabled {
            let _ = self
                .ledger
                .revoke_all_user_sessions(target_user_id, None, Utc::now())?;
        }
        self.audit(
            "auth.account.status_changed",
            Some(actor_user_id),
            None,
            format!("Account status for {} set to {:?}", target.email, status),
            serde_json::json!({ "target_user_id": target_user_id, "status": status }),
        );
        Ok(Self::to_public_user(&target))
    }

    pub fn verify_csrf(session_csrf: &str, header_csrf: Option<&str>) -> bool {
        let Some(provided) = header_csrf.map(str::trim).filter(|s| !s.is_empty()) else {
            return false;
        };
        session_csrf.as_bytes().ct_eq(provided.as_bytes()).into()
    }

    fn audit(
        &self,
        event_type: &str,
        user_id: Option<&str>,
        session_id: Option<&str>,
        summary: String,
        metadata: serde_json::Value,
    ) {
        let _ = AuditService::record(
            &self.ledger,
            AuditCategory::Auth,
            event_type,
            user_id.map(ToString::to_string),
            session_id.map(ToString::to_string),
            None,
            None,
            None,
            None,
            &self.policy_version,
            vec![],
            summary,
            metadata,
        );
    }
}

fn normalize_and_validate_email(raw: &str) -> AppResult<String> {
    let email = raw.trim().to_ascii_lowercase();
    if email.is_empty() || email.len() > 254 {
        return Err(AgamottoError::Validation(
            "Valid email address is required".into(),
        ));
    }
    let Some((local, domain)) = email.split_once('@') else {
        return Err(AgamottoError::Validation(
            "Valid email address is required".into(),
        ));
    };
    if local.is_empty() || domain.len() < 3 || !domain.contains('.') || email.contains(' ') {
        return Err(AgamottoError::Validation(
            "Valid email address is required".into(),
        ));
    }
    Ok(email)
}
