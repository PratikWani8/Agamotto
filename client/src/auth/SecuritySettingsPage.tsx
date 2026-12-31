import { useCallback, useEffect, useState } from 'react';
import { toast } from 'sonner';
import {
  Copy,
  KeyRound,
  Laptop,
  Loader2,
  LogOut,
  RefreshCw,
  ShieldCheck,
  ShieldOff,
  Trash2,
  Users,
} from 'lucide-react';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Input, Label } from '@/components/ui/controls';
import { NativeSelect } from '@/components/ui/interactive';
import { PageHeader } from '@/components/StateViews';
import { ApiClientError } from '@/services/api';
import { formatDateTime, formatEnumLabel } from '@/utils/format';
import {
  base64UrlToBuffer,
  bufferToBase64Url,
  changePasswordApi,
  confirmMfaEnrollmentApi,
  deletePasskeyApi,
  disableMfaApi,
  enrollMfaApi,
  finishPasskeyRegisterApi,
  listPasskeysApi,
  listSessionsApi,
  listUsersApi,
  logoutAllApi,
  regenerateRecoveryCodesApi,
  revokeSessionApi,
  startPasskeyRegisterApi,
  updateUserRoleApi,
  updateUserStatusApi,
} from './auth.service';
import { useAuth } from './AuthContext';
import { StepUpModal } from './StepUpModal';
import type { MfaEnrollResponse, PublicPasskey, PublicUser, Role, SessionInfo } from './types';

export function SecuritySettingsPage() {
  const { user, can, passkeysEnabled, refreshAuth, applyCsrfToken, logout, stepUpValid } = useAuth();

  const [sessions, setSessions] = useState<SessionInfo[]>([]);
  const [passkeys, setPasskeys] = useState<PublicPasskey[]>([]);
  const [users, setUsers] = useState<PublicUser[]>([]);
  const [loading, setLoading] = useState(true);

  // MFA state
  const [enrollData, setEnrollData] = useState<MfaEnrollResponse | null>(null);
  const [enrollCode, setEnrollCode] = useState('');
  const [recoveryCodes, setRecoveryCodes] = useState<string[] | null>(null);
  const [disablePassword, setDisablePassword] = useState('');
  const [disableCode, setDisableCode] = useState('');

  // Recovery regen state
  const [regenPassword, setRegenPassword] = useState('');
  const [regenCode, setRegenCode] = useState('');

  // Password change state
  const [currPwd, setCurrPwd] = useState('');
  const [newPwd, setNewPwd] = useState('');
  const [pwdMfa, setPwdMfa] = useState('');

  // Passkey register
  const [passkeyLabel, setPasskeyLabel] = useState('');

  // Step-up modal state
  const [stepUpOpen, setStepUpOpen] = useState(false);
  const [pendingAction, setPendingAction] = useState<(() => Promise<void>) | null>(null);

  const loadAll = useCallback(async () => {
    setLoading(true);
    try {
      const [ses, pks] = await Promise.all([listSessionsApi(), listPasskeysApi()]);
      setSessions(ses);
      setPasskeys(pks);
      if (can('USERS_READ')) {
        const u = await listUsersApi();
        setUsers(u);
      }
    } catch {
      // Handled by interceptors / toast where needed.
    } finally {
      setLoading(false);
    }
  }, [can]);

  useEffect(() => {
    void loadAll();
  }, [loadAll]);

  const withStepUp = (fn: () => Promise<void>) => {
    if (stepUpValid) {
      void fn();
      return;
    }
    setPendingAction(() => fn);
    setStepUpOpen(true);
  };

  const handleStartMfa = async () => {
    try {
      const data = await enrollMfaApi();
      setEnrollData(data);
    } catch (err) {
      toast.error(err instanceof ApiClientError ? err.message : 'Unable to start MFA enrollment');
    }
  };

  const handleConfirmMfa = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      const res = await confirmMfaEnrollmentApi(enrollCode.trim());
      setRecoveryCodes(res.recovery_codes);
      setEnrollData(null);
      setEnrollCode('');
      await refreshAuth();
      toast.success('MFA enabled! Save your recovery codes below.');
    } catch (err) {
      toast.error(err instanceof ApiClientError ? err.message : 'Invalid TOTP code');
    }
  };

  const handleDisableMfa = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await disableMfaApi(disablePassword, disableCode.trim());
      setDisablePassword('');
      setDisableCode('');
      await refreshAuth();
      toast.success('MFA disabled');
    } catch (err) {
      toast.error(err instanceof ApiClientError ? err.message : 'Failed to disable MFA');
    }
  };

  const handleRegenerateCodes = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      const codes = await regenerateRecoveryCodesApi(
        regenPassword,
        user?.mfa_enabled ? regenCode.trim() : undefined
      );
      setRecoveryCodes(codes);
      setRegenPassword('');
      setRegenCode('');
      await refreshAuth();
      toast.success('Generated 10 new single-use recovery codes');
    } catch (err) {
      toast.error(err instanceof ApiClientError ? err.message : 'Failed to regenerate codes');
    }
  };

  const handleChangePassword = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      const res = await changePasswordApi({
        current_password: currPwd,
        new_password: newPwd,
        mfa_code: user?.mfa_enabled ? pwdMfa.trim() : undefined,
      });
      applyCsrfToken(res.csrf_token);
      setCurrPwd('');
      setNewPwd('');
      setPwdMfa('');
      await loadAll();
      toast.success('Password updated and other sessions revoked');
    } catch (err) {
      toast.error(err instanceof ApiClientError ? err.message : 'Failed to change password');
    }
  };

  const handleRegisterPasskey = async () => {
    if (!window.PublicKeyCredential) {
      toast.error('WebAuthn passkeys are not supported by this browser');
      return;
    }
    try {
      const label = passkeyLabel.trim() || 'Device Passkey';
      const { challenge_id, options } = await startPasskeyRegisterApi(label);
      const pub = (options as { publicKey?: Record<string, unknown> }).publicKey ?? options;
      const userObj = pub.user as { id: string; name: string; displayName: string };
      const excludeCreds = Array.isArray(pub.excludeCredentials)
        ? pub.excludeCredentials.map((c: { id: string; type?: string }) => ({
            ...c,
            id: base64UrlToBuffer(c.id),
          }))
        : undefined;

      const cred = (await navigator.credentials.create({
        publicKey: {
          ...pub,
          challenge: base64UrlToBuffer(String(pub.challenge)),
          user: { ...userObj, id: base64UrlToBuffer(userObj.id) },
          excludeCredentials: excludeCreds,
        } as PublicKeyCredentialCreationOptions,
      })) as PublicKeyCredential | null;

      if (!cred) return;
      const resp = cred.response as AuthenticatorAttestationResponse;
      const payload = {
        id: cred.id,
        rawId: bufferToBase64Url(cred.rawId),
        type: cred.type,
        response: {
          attestationObject: bufferToBase64Url(resp.attestationObject),
          clientDataJSON: bufferToBase64Url(resp.clientDataJSON),
        },
      };
      await finishPasskeyRegisterApi({ challenge_id, label, credential: payload });
      setPasskeyLabel('');
      await loadAll();
      toast.success('Passkey registered');
    } catch (err) {
      toast.error(err instanceof ApiClientError ? err.message : 'Passkey registration failed');
    }
  };

  const copyRecoveryCodes = async () => {
    if (!recoveryCodes) return;
    try {
      await navigator.clipboard.writeText(recoveryCodes.join('\n'));
      toast.success('Recovery codes copied');
    } catch {
      toast.error('Clipboard access denied');
    }
  };

  return (
    <div className="space-y-6">
      <PageHeader
        title="Account Security"
        description="Manage multi-factor authentication, recovery codes, passkeys, password, active sessions, and RBAC."
        actions={
          <Button variant="outline" size="sm" onClick={() => void loadAll()} disabled={loading}>
            <RefreshCw className={`h-3.5 w-3.5 ${loading ? 'animate-spin' : ''}`} />
            Refresh
          </Button>
        }
      />

      {/* One-time recovery codes display */}
      {recoveryCodes && (
        <Card className="border-[#D99A38]/40 bg-[#D99A38]/8">
          <CardHeader className="flex flex-row items-start justify-between space-y-0">
            <div>
              <CardTitle>Save your single-use recovery codes</CardTitle>
              <CardDescription>
                These codes are displayed only once and stored strictly as salted cryptographic hashes.
              </CardDescription>
            </div>
            <Button variant="outline" size="sm" onClick={() => void copyRecoveryCodes()}>
              <Copy className="h-3.5 w-3.5" />
              Copy all
            </Button>
          </CardHeader>
          <CardContent className="space-y-3">
            <div className="grid grid-cols-2 gap-2 sm:grid-cols-5">
              {recoveryCodes.map((c) => (
                <code
                  key={c}
                  className="rounded-lg border border-border bg-card px-2.5 py-1.5 text-center font-mono text-xs font-semibold"
                >
                  {c}
                </code>
              ))}
            </div>
            <Button variant="ghost" size="sm" onClick={() => setRecoveryCodes(null)}>
              I have saved these codes
            </Button>
          </CardContent>
        </Card>
      )}

      <div className="grid gap-5 lg:grid-cols-2">
        {/* MFA Card */}
        <Card>
          <CardHeader className="flex flex-row items-start justify-between space-y-0">
            <div>
              <CardTitle className="flex items-center gap-2">
                {user?.mfa_enabled ? (
                  <ShieldCheck className="h-4 w-4 text-[#229B70]" />
                ) : (
                  <ShieldOff className="h-4 w-4 text-muted-foreground" />
                )}
                Two-Factor Authentication (TOTP)
              </CardTitle>
              <CardDescription>
                Compatible with Google Authenticator, Microsoft Authenticator, and Authy.
              </CardDescription>
            </div>
            <Badge variant={user?.mfa_enabled ? 'success' : 'outline'}>
              {user?.mfa_enabled ? 'Enabled' : 'Disabled'}
            </Badge>
          </CardHeader>
          <CardContent className="space-y-4">
            {!user?.mfa_enabled && !enrollData && (
              <Button size="sm" onClick={() => void handleStartMfa()}>
                Enroll authenticator app
              </Button>
            )}

            {enrollData && (
              <form onSubmit={handleConfirmMfa} className="space-y-4">
                <div className="flex flex-col items-center gap-3 rounded-lg border border-border bg-muted/30 p-4 sm:flex-row">
                  <img
                    src={enrollData.qr_code_data_url}
                    alt="TOTP QR code"
                    className="h-32 w-32 rounded-lg bg-white p-1"
                  />
                  <div className="space-y-1.5 text-xs">
                    <div className="font-semibold">Manual setup key</div>
                    <code className="block break-all rounded bg-card px-2 py-1 font-mono text-[11px]">
                      {enrollData.manual_secret}
                    </code>
                    <p className="text-[11px] text-muted-foreground">
                      Scan the QR code or enter this key in your authenticator app, then verify the 6-digit code below.
                    </p>
                  </div>
                </div>
                <div className="flex gap-2">
                  <Input
                    required
                    placeholder="123456"
                    value={enrollCode}
                    onChange={(e) => setEnrollCode(e.target.value)}
                    className="font-mono tracking-widest"
                  />
                  <Button type="submit">Confirm</Button>
                  <Button type="button" variant="outline" onClick={() => setEnrollData(null)}>
                    Cancel
                  </Button>
                </div>
              </form>
            )}

            {user?.mfa_enabled && (
              <div className="space-y-4">
                <div className="text-xs text-muted-foreground">
                  Recovery codes remaining:{' '}
                  <strong className="text-foreground tabular-nums">
                    {user.recovery_codes_remaining}
                  </strong>
                </div>

                <form onSubmit={handleRegenerateCodes} className="space-y-2 rounded-lg border border-border p-3">
                  <div className="text-xs font-semibold">Regenerate recovery codes</div>
                  <div className="grid gap-2 sm:grid-cols-2">
                    <Input
                      type="password"
                      required
                      placeholder="Current password"
                      value={regenPassword}
                      onChange={(e) => setRegenPassword(e.target.value)}
                    />
                    <Input
                      required
                      placeholder="6-digit MFA code"
                      value={regenCode}
                      onChange={(e) => setRegenCode(e.target.value)}
                      className="font-mono"
                    />
                  </div>
                  <Button type="submit" size="sm" variant="outline">
                    Regenerate 10 codes
                  </Button>
                </form>

                <form onSubmit={handleDisableMfa} className="space-y-2 rounded-lg border border-[#D9535D]/25 bg-[#D9535D]/5 p-3">
                  <div className="text-xs font-semibold text-[#B4333D] dark:text-[#F17E87]">
                    Disable MFA
                  </div>
                  <div className="grid gap-2 sm:grid-cols-2">
                    <Input
                      type="password"
                      required
                      placeholder="Current password"
                      value={disablePassword}
                      onChange={(e) => setDisablePassword(e.target.value)}
                    />
                    <Input
                      required
                      placeholder="6-digit MFA code"
                      value={disableCode}
                      onChange={(e) => setDisableCode(e.target.value)}
                      className="font-mono"
                    />
                  </div>
                  <Button type="submit" size="sm" variant="destructive">
                    Disable MFA
                  </Button>
                </form>
              </div>
            )}
          </CardContent>
        </Card>

        {/* Password Change Card */}
        <Card>
          <CardHeader>
            <CardTitle>Change password</CardTitle>
            <CardDescription>
              Requires 12+ characters with strong diversity. Rotates your session and revokes all other devices.
            </CardDescription>
          </CardHeader>
          <CardContent>
            <form onSubmit={handleChangePassword} className="space-y-3">
              <div className="space-y-1">
                <Label htmlFor="cp-curr">Current password</Label>
                <Input
                  id="cp-curr"
                  type="password"
                  required
                  value={currPwd}
                  onChange={(e) => setCurrPwd(e.target.value)}
                />
              </div>
              <div className="space-y-1">
                <Label htmlFor="cp-new">New password</Label>
                <Input
                  id="cp-new"
                  type="password"
                  required
                  value={newPwd}
                  onChange={(e) => setNewPwd(e.target.value)}
                  placeholder="At least 12 characters"
                />
              </div>
              {user?.mfa_enabled && (
                <div className="space-y-1">
                  <Label htmlFor="cp-mfa">6-digit MFA code</Label>
                  <Input
                    id="cp-mfa"
                    required
                    value={pwdMfa}
                    onChange={(e) => setPwdMfa(e.target.value)}
                    className="font-mono"
                  />
                </div>
              )}
              <Button type="submit" size="sm">
                Update password
              </Button>
            </form>
          </CardContent>
        </Card>
      </div>

      {/* Passkeys */}
      <Card>
        <CardHeader className="flex flex-row items-start justify-between space-y-0">
          <div>
            <CardTitle className="flex items-center gap-2">
              <KeyRound className="h-4 w-4 text-primary" />
              Passkeys (WebAuthn)
            </CardTitle>
            <CardDescription>
              Hardware-backed passwordless authentication validated by RP ID, origin, and signature counter.
            </CardDescription>
          </div>
          <Badge variant={passkeysEnabled ? 'secondary' : 'outline'}>
            {passkeysEnabled ? 'Enabled' : 'Not configured'}
          </Badge>
        </CardHeader>
        <CardContent className="space-y-4">
          {passkeysEnabled && (
            <div className="flex flex-wrap gap-2">
              <Input
                placeholder="Passkey label (e.g. MacBook TouchID)"
                value={passkeyLabel}
                onChange={(e) => setPasskeyLabel(e.target.value)}
                className="max-w-xs"
              />
              <Button size="sm" onClick={() => void handleRegisterPasskey()}>
                Register passkey
              </Button>
            </div>
          )}

          {passkeys.length === 0 ? (
            <p className="text-xs text-muted-foreground">No passkeys registered on your account.</p>
          ) : (
            <div className="divide-y divide-border/70">
              {passkeys.map((pk) => (
                <div key={pk.passkey_id} className="flex items-center justify-between py-2.5 text-xs">
                  <div>
                    <div className="font-semibold">{pk.label}</div>
                    <div className="text-[11px] text-muted-foreground">
                      Added {formatDateTime(pk.created_at)}
                      {pk.last_used_at ? ` · Last used ${formatDateTime(pk.last_used_at)}` : ''}
                    </div>
                  </div>
                  <Button
                    variant="ghost"
                    size="icon-sm"
                    aria-label={`Revoke ${pk.label}`}
                    onClick={async () => {
                      await deletePasskeyApi(pk.passkey_id);
                      await loadAll();
                      toast.success('Passkey revoked');
                    }}
                  >
                    <Trash2 className="h-3.5 w-3.5 text-[#D9535D]" />
                  </Button>
                </div>
              ))}
            </div>
          )}
        </CardContent>
      </Card>

      {/* Active Sessions */}
      <Card>
        <CardHeader className="flex flex-row items-start justify-between space-y-0">
          <div>
            <CardTitle className="flex items-center gap-2">
              <Laptop className="h-4 w-4 text-primary" />
              Active sessions
            </CardTitle>
            <CardDescription>
              Server-managed HttpOnly cookie sessions with idle timeout and immediate revocation.
            </CardDescription>
          </div>
          <Button
            variant="destructive"
            size="sm"
            onClick={() =>
              withStepUp(async () => {
                await logoutAllApi();
                await logout();
                toast.success('Signed out from all devices');
              })
            }
          >
            <LogOut className="h-3.5 w-3.5" />
            Logout all devices
          </Button>
        </CardHeader>
        <CardContent>
          {loading ? (
            <div className="flex items-center gap-2 py-4 text-xs text-muted-foreground">
              <Loader2 className="h-3.5 w-3.5 animate-spin" /> Loading sessions…
            </div>
          ) : (
            <div className="divide-y divide-border/70">
              {sessions.map((ses) => (
                <div key={ses.session_id} className="flex flex-wrap items-center justify-between gap-3 py-3 text-xs">
                  <div className="space-y-0.5">
                    <div className="flex items-center gap-2">
                      <span className="font-semibold">
                        {ses.device_label} · {ses.browser_label}
                      </span>
                      {ses.is_current && <Badge variant="success">Current</Badge>}
                      {ses.mfa_verified && <Badge variant="secondary">MFA</Badge>}
                    </div>
                    <div className="text-[11px] text-muted-foreground font-mono">
                      IP: {ses.ip_address ?? 'loopback'} · Last active {formatDateTime(ses.last_activity_at)}
                    </div>
                  </div>
                  {!ses.is_current && (
                    <Button
                      variant="outline"
                      size="sm"
                      onClick={async () => {
                        await revokeSessionApi(ses.session_id);
                        await loadAll();
                        toast.success('Session revoked');
                      }}
                    >
                      Revoke
                    </Button>
                  )}
                </div>
              ))}
            </div>
          )}
        </CardContent>
      </Card>

      {/* Admin User Management (RBAC) */}
      {can('USERS_READ') && (
        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <Users className="h-4 w-4 text-primary" />
              User &amp; Role Management
            </CardTitle>
            <CardDescription>
              Administrator-only controls. Users cannot modify their own role or disable the last active admin.
            </CardDescription>
          </CardHeader>
          <CardContent className="divide-y divide-border/70">
            {users.map((u) => {
              const isSelf = u.user_id === user?.user_id;
              return (
                <div key={u.user_id} className="flex flex-wrap items-center justify-between gap-3 py-3 text-xs">
                  <div>
                    <div className="flex items-center gap-2 font-semibold">
                      <span>{u.display_name}</span>
                      {isSelf && <Badge variant="secondary">You</Badge>}
                      {u.mfa_enabled && <Badge variant="success">MFA</Badge>}
                    </div>
                    <div className="font-mono text-[11px] text-muted-foreground">{u.email}</div>
                  </div>

                  <div className="flex items-center gap-2">
                    <NativeSelect
                      aria-label={`Role for ${u.email}`}
                      value={u.role}
                      disabled={isSelf || !can('USERS_MANAGE')}
                      onChange={(e) => {
                        const nextRole = e.target.value as Role;
                        withStepUp(async () => {
                          await updateUserRoleApi(u.user_id, nextRole);
                          await loadAll();
                          toast.success(`Role updated to ${formatEnumLabel(nextRole)}`);
                        });
                      }}
                    >
                      <option value="ADMINISTRATOR">Administrator</option>
                      <option value="SECURITY_OPERATOR">Security Operator</option>
                      <option value="READ_ONLY_AUDITOR">Read-Only Auditor</option>
                    </NativeSelect>
                    <Button
                      variant="outline"
                      size="sm"
                      disabled={isSelf || !can('USERS_MANAGE')}
                      onClick={() =>
                        withStepUp(async () => {
                          const nextStatus = u.status === 'ACTIVE' ? 'DISABLED' : 'ACTIVE';
                          await updateUserStatusApi(u.user_id, nextStatus);
                          await loadAll();
                          toast.success(`Account ${nextStatus.toLowerCase()}`);
                        })
                      }
                    >
                      {u.status === 'ACTIVE' ? 'Disable' : 'Enable'}
                    </Button>
                  </div>
                </div>
              );
            })}
          </CardContent>
        </Card>
      )}

      <StepUpModal
        open={stepUpOpen}
        onOpenChange={setStepUpOpen}
        onVerified={() => {
          if (pendingAction) {
            const fn = pendingAction;
            setPendingAction(null);
            void fn();
          }
        }}
      />
    </div>
  );
}
