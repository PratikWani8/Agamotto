import { useState } from 'react';
import { Link, useLocation, useNavigate } from 'react-router-dom';
import { Eye, EyeOff, KeyRound, Loader2, ShieldAlert } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input, Label } from '@/components/ui/controls';
import { ApiClientError } from '@/services/api';
import {
  base64UrlToBuffer,
  bufferToBase64Url,
  finishPasskeyLoginApi,
  loginApi,
  startPasskeyLoginApi,
} from './auth.service';
import { useAuth } from './AuthContext';
import { AuthShell } from './AuthShell';

export function LoginPage() {
  const navigate = useNavigate();
  const location = useLocation();
  const { applyLoginSuccess, setPendingMfaToken, passkeysEnabled } = useAuth();

  const from =
    (location.state as { from?: { pathname?: string } } | null)?.from?.pathname || '/dashboard';

  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [showPassword, setShowPassword] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [passkeyBusy, setPasskeyBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setSubmitting(true);
    try {
      const res = await loginApi(email.trim(), password);
      if (res.mfa_required && res.mfa_challenge_token) {
        setPendingMfaToken(res.mfa_challenge_token);
        navigate('/auth/mfa', { state: { from }, replace: true });
        return;
      }
      if (res.user && res.csrf_token) {
        applyLoginSuccess(res.user, res.csrf_token);
        navigate(from, { replace: true });
      }
    } catch (err) {
      setError(
        err instanceof ApiClientError ? err.message : 'Unable to sign in. Please try again.'
      );
    } finally {
      setSubmitting(false);
    }
  };

  const handlePasskeyLogin = async () => {
    setError(null);
    if (!email.trim()) {
      setError('Enter your email address first to sign in with a passkey.');
      return;
    }
    if (!window.PublicKeyCredential) {
      setError('Passkeys are not supported by this browser.');
      return;
    }
    setPasskeyBusy(true);
    try {
      const { challenge_id, options } = await startPasskeyLoginApi(email.trim());
      const pub = (options as { publicKey?: Record<string, unknown> }).publicKey ?? options;
      const allowCreds = Array.isArray(pub.allowCredentials)
        ? pub.allowCredentials.map((c: { id: string; type?: string; transports?: string[] }) => ({
            ...c,
            id: base64UrlToBuffer(c.id),
          }))
        : undefined;

      const assertion = (await navigator.credentials.get({
        publicKey: {
          ...pub,
          challenge: base64UrlToBuffer(String(pub.challenge)),
          allowCredentials: allowCreds,
        } as PublicKeyCredentialRequestOptions,
      })) as PublicKeyCredential | null;

      if (!assertion) {
        setError('Passkey prompt was cancelled.');
        return;
      }
      const resp = assertion.response as AuthenticatorAssertionResponse;
      const payload = {
        id: assertion.id,
        rawId: bufferToBase64Url(assertion.rawId),
        type: assertion.type,
        response: {
          authenticatorData: bufferToBase64Url(resp.authenticatorData),
          clientDataJSON: bufferToBase64Url(resp.clientDataJSON),
          signature: bufferToBase64Url(resp.signature),
          userHandle: resp.userHandle ? bufferToBase64Url(resp.userHandle) : null,
        },
      };
      const done = await finishPasskeyLoginApi({ challenge_id, credential: payload });
      if (done.user && done.csrf_token) {
        applyLoginSuccess(done.user, done.csrf_token);
        navigate(from, { replace: true });
      }
    } catch (err) {
      setError(
        err instanceof ApiClientError
          ? err.message
          : 'Passkey sign-in failed. Please try your password.'
      );
    } finally {
      setPasskeyBusy(false);
    }
  };

  return (
    <AuthShell
      title="Sign in to Agamotto"
      description="Authenticate to access the Security Console, approval queue, and audit ledger."
      backTo="/"
      backLabel="Back to home"
    >
      <form onSubmit={handleSubmit} className="space-y-4">
        {error && (
          <div
            role="alert"
            className="flex items-start gap-2 rounded-lg border border-[#D9535D]/30 bg-[#D9535D]/10 px-3 py-2.5 text-xs text-[#B4333D] dark:text-[#F17E87]"
          >
            <ShieldAlert className="mt-0.5 h-4 w-4 shrink-0" />
            <span>{error}</span>
          </div>
        )}

        <div className="space-y-1.5">
          <Label htmlFor="login-email">Email address</Label>
          <Input
            id="login-email"
            type="email"
            autoComplete="email"
            required
            value={email}
            onChange={(e) => setEmail(e.target.value)}
            placeholder="operator@company.com"
          />
        </div>

        <div className="space-y-1.5">
          <div className="flex items-center justify-between">
            <Label htmlFor="login-password">Password</Label>
            <Link
              to="/auth/forgot-password"
              className="text-[11px] font-medium text-primary hover:underline"
            >
              Forgot password?
            </Link>
          </div>
          <div className="relative">
            <Input
              id="login-password"
              type={showPassword ? 'text' : 'password'}
              autoComplete="current-password"
              required
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              className="pr-10"
              placeholder="Enter your password"
            />
            <button
              type="button"
              onClick={() => setShowPassword((v) => !v)}
              aria-label={showPassword ? 'Hide password' : 'Show password'}
              className="absolute right-2.5 top-1/2 -translate-y-1/2 text-muted-foreground hover:text-foreground"
            >
              {showPassword ? <EyeOff className="h-4 w-4" /> : <Eye className="h-4 w-4" />}
            </button>
          </div>
        </div>

        <Button type="submit" className="w-full" disabled={submitting || passkeyBusy}>
          {submitting && <Loader2 className="h-4 w-4 animate-spin" />}
          Sign in
        </Button>

        {passkeysEnabled && (
          <Button
            type="button"
            variant="outline"
            className="w-full"
            disabled={submitting || passkeyBusy}
            onClick={() => void handlePasskeyLogin()}
          >
            {passkeyBusy ? (
              <Loader2 className="h-4 w-4 animate-spin" />
            ) : (
              <KeyRound className="h-4 w-4" />
            )}
            Sign in with Passkey
          </Button>
        )}
      </form>

      <p className="mt-5 text-center text-xs text-muted-foreground">
        Need an account?{' '}
        <Link to="/auth/register" className="font-medium text-primary hover:underline">
          Create account
        </Link>
      </p>
    </AuthShell>
  );
}
