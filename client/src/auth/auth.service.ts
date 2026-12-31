import { apiClient, apiUrl } from '@/services/api';
import type { ApiResponse } from '@/types/api';
import type {
  AccountStatus,
  AuthMeResponse,
  ForgotPasswordResponse,
  LoginResponse,
  MfaEnrollResponse,
  PublicPasskey,
  PublicUser,
  Role,
  SessionInfo,
  StepUpResponse,
} from './types';

export async function fetchMe(signal?: AbortSignal): Promise<AuthMeResponse> {
  const res = await apiClient.get<ApiResponse<AuthMeResponse>>(apiUrl('/auth/me'), { signal });
  return res.data.data;
}

export async function loginApi(email: string, password: string): Promise<LoginResponse> {
  const res = await apiClient.post<ApiResponse<LoginResponse>>(apiUrl('/auth/login'), {
    email,
    password,
  });
  return res.data.data;
}

export async function registerApi(payload: {
  email: string;
  password: string;
  display_name: string;
  role?: Role;
}): Promise<PublicUser> {
  const res = await apiClient.post<ApiResponse<PublicUser>>(apiUrl('/auth/register'), payload);
  return res.data.data;
}

export async function logoutApi(): Promise<void> {
  await apiClient.post(apiUrl('/auth/logout'));
}

export async function logoutAllApi(): Promise<{ message: string }> {
  const res = await apiClient.post<ApiResponse<{ message: string }>>(apiUrl('/auth/logout-all'));
  return res.data.data;
}

export async function verifyMfaLoginApi(payload: {
  challenge_token: string;
  code: string;
  is_recovery_code?: boolean;
}): Promise<{ verified: boolean; csrf_token: string; user: PublicUser }> {
  const res = await apiClient.post<
    ApiResponse<{ verified: boolean; csrf_token: string; user: PublicUser }>
  >(apiUrl('/auth/mfa/verify'), payload);
  return res.data.data;
}

export async function enrollMfaApi(): Promise<MfaEnrollResponse> {
  const res = await apiClient.post<ApiResponse<MfaEnrollResponse>>(apiUrl('/auth/mfa/enroll'));
  return res.data.data;
}

export async function confirmMfaEnrollmentApi(
  code: string
): Promise<{ verified: boolean; mfa_enabled: boolean; recovery_codes: string[] }> {
  const res = await apiClient.post<
    ApiResponse<{ verified: boolean; mfa_enabled: boolean; recovery_codes: string[] }>
  >(apiUrl('/auth/mfa/verify'), { code });
  return res.data.data;
}

export async function disableMfaApi(password: string, code: string): Promise<void> {
  await apiClient.post(apiUrl('/auth/mfa/disable'), { password, code });
}

export async function regenerateRecoveryCodesApi(
  password: string,
  code?: string
): Promise<string[]> {
  const res = await apiClient.post<ApiResponse<{ recovery_codes: string[] }>>(
    apiUrl('/auth/mfa/recovery-codes'),
    { password, code }
  );
  return res.data.data.recovery_codes;
}

export async function listSessionsApi(): Promise<SessionInfo[]> {
  const res = await apiClient.get<ApiResponse<SessionInfo[]>>(apiUrl('/auth/sessions'));
  return res.data.data;
}

export async function revokeSessionApi(sessionId: string): Promise<void> {
  await apiClient.delete(apiUrl(`/auth/sessions/${encodeURIComponent(sessionId)}`));
}

export async function changePasswordApi(payload: {
  current_password: string;
  new_password: string;
  mfa_code?: string;
}): Promise<{ message: string; csrf_token: string }> {
  const res = await apiClient.post<ApiResponse<{ message: string; csrf_token: string }>>(
    apiUrl('/auth/password/change'),
    payload
  );
  return res.data.data;
}

export async function forgotPasswordApi(email: string): Promise<ForgotPasswordResponse> {
  const res = await apiClient.post<ApiResponse<ForgotPasswordResponse>>(
    apiUrl('/auth/password/forgot'),
    { email }
  );
  return res.data.data;
}

export async function resetPasswordApi(token: string, new_password: string): Promise<void> {
  await apiClient.post(apiUrl('/auth/password/reset'), { token, new_password });
}

export async function stepUpApi(password: string, mfa_code?: string): Promise<StepUpResponse> {
  const res = await apiClient.post<ApiResponse<StepUpResponse>>(apiUrl('/auth/step-up'), {
    password,
    mfa_code,
  });
  return res.data.data;
}

export async function listPasskeysApi(): Promise<PublicPasskey[]> {
  const res = await apiClient.get<ApiResponse<PublicPasskey[]>>(apiUrl('/auth/passkeys'));
  return res.data.data;
}

export async function deletePasskeyApi(id: string): Promise<void> {
  await apiClient.delete(apiUrl(`/auth/passkeys/${encodeURIComponent(id)}`));
}

export async function startPasskeyRegisterApi(
  label: string
): Promise<{ challenge_id: string; options: Record<string, unknown> }> {
  const res = await apiClient.post<
    ApiResponse<{ challenge_id: string; options: Record<string, unknown> }>
  >(apiUrl('/auth/passkeys/register/start'), { label });
  return res.data.data;
}

export async function finishPasskeyRegisterApi(payload: {
  challenge_id: string;
  label: string;
  credential: unknown;
}): Promise<PublicPasskey> {
  const res = await apiClient.post<ApiResponse<PublicPasskey>>(
    apiUrl('/auth/passkeys/register/finish'),
    payload
  );
  return res.data.data;
}

export async function startPasskeyLoginApi(
  email: string
): Promise<{ challenge_id: string; options: Record<string, unknown> }> {
  const res = await apiClient.post<
    ApiResponse<{ challenge_id: string; options: Record<string, unknown> }>
  >(apiUrl('/auth/passkeys/login/start'), { email });
  return res.data.data;
}

export async function finishPasskeyLoginApi(payload: {
  challenge_id: string;
  credential: unknown;
}): Promise<LoginResponse> {
  const res = await apiClient.post<ApiResponse<LoginResponse>>(
    apiUrl('/auth/passkeys/login/finish'),
    payload
  );
  return res.data.data;
}

export async function listUsersApi(): Promise<PublicUser[]> {
  const res = await apiClient.get<ApiResponse<PublicUser[]>>(apiUrl('/auth/users'));
  return res.data.data;
}

export async function updateUserRoleApi(userId: string, role: Role): Promise<PublicUser> {
  const res = await apiClient.post<ApiResponse<PublicUser>>(
    apiUrl(`/auth/users/${encodeURIComponent(userId)}/role`),
    { role }
  );
  return res.data.data;
}

export async function updateUserStatusApi(
  userId: string,
  status: AccountStatus
): Promise<PublicUser> {
  const res = await apiClient.post<ApiResponse<PublicUser>>(
    apiUrl(`/auth/users/${encodeURIComponent(userId)}/status`),
    { status }
  );
  return res.data.data;
}

// ---- WebAuthn Base64URL conversion helpers ----
export function base64UrlToBuffer(value: string): ArrayBuffer {
  const padded = value.replace(/-/g, '+').replace(/_/g, '/');
  const padLen = (4 - (padded.length % 4)) % 4;
  const binary = atob(padded + '='.repeat(padLen));
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i += 1) bytes[i] = binary.charCodeAt(i);
  return bytes.buffer;
}

export function bufferToBase64Url(buf: ArrayBuffer): string {
  const bytes = new Uint8Array(buf);
  let binary = '';
  for (let i = 0; i < bytes.byteLength; i += 1) binary += String.fromCharCode(bytes[i]);
  return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}
