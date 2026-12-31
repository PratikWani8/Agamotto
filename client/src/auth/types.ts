export type Role = 'ADMINISTRATOR' | 'SECURITY_OPERATOR' | 'READ_ONLY_AUDITOR';

export type AccountStatus = 'ACTIVE' | 'DISABLED';

export type Permission =
  | 'DASHBOARD_READ'
  | 'AGENTS_READ'
  | 'AGENTS_WRITE'
  | 'SESSIONS_READ'
  | 'SESSIONS_WRITE'
  | 'SOURCES_READ'
  | 'SOURCES_WRITE'
  | 'FILES_READ'
  | 'FILES_WRITE'
  | 'LINEAGE_READ'
  | 'DECISIONS_READ'
  | 'DECISIONS_EVALUATE'
  | 'APPROVALS_READ'
  | 'APPROVALS_RESOLVE'
  | 'AUDIT_READ'
  | 'POLICIES_READ'
  | 'POLICIES_WRITE'
  | 'INTEGRATIONS_READ'
  | 'INTEGRATIONS_WRITE'
  | 'USERS_READ'
  | 'USERS_MANAGE'
  | 'AUTH_SETTINGS_MANAGE'
  | 'SESSIONS_MANAGE_OWN'
  | 'SESSIONS_MANAGE_ALL'
  | 'WS_SUBSCRIBE';

export interface PublicUser {
  user_id: string;
  email: string;
  display_name: string;
  role: Role;
  permissions: Permission[];
  status: AccountStatus;
  mfa_enabled: boolean;
  recovery_codes_remaining: number;
  last_login_at: string | null;
  created_at: string;
  updated_at: string;
}

export interface AuthMeResponse {
  auth_enabled: boolean;
  authenticated: boolean;
  user: PublicUser | null;
  csrf_token: string | null;
  step_up_valid: boolean;
  step_up_expires_at: string | null;
  passkeys_enabled: boolean;
  allow_open_registration: boolean;
}

export interface LoginResponse {
  mfa_required: boolean;
  mfa_challenge_token: string | null;
  csrf_token: string | null;
  user: PublicUser | null;
}

export interface MfaEnrollResponse {
  manual_secret: string;
  otpauth_uri: string;
  qr_code_data_url: string;
}

export interface SessionInfo {
  session_id: string;
  device_label: string;
  browser_label: string;
  ip_address: string | null;
  mfa_verified: boolean;
  is_current: boolean;
  created_at: string;
  last_activity_at: string;
  expires_at: string;
}

export interface PublicPasskey {
  passkey_id: string;
  label: string;
  created_at: string;
  last_used_at: string | null;
}

export interface ForgotPasswordResponse {
  message: string;
  dev_reset_token?: string;
}

export interface StepUpResponse {
  verified: boolean;
  expires_at: string;
}
