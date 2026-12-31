import { useState } from 'react';
import { Link, Navigate, useLocation, useNavigate } from 'react-router-dom';
import { Loader2, ShieldAlert } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input, Label } from '@/components/ui/controls';
import { ApiClientError } from '@/services/api';
import { verifyMfaLoginApi } from './auth.service';
import { useAuth } from './AuthContext';
import { AuthShell } from './AuthShell';

export function MfaChallengePage() {
  const navigate = useNavigate();
  const location = useLocation();
  const { pendingMfaToken, applyLoginSuccess } = useAuth();

  const from =
    (location.state as { from?: string } | null)?.from || '/dashboard';

  const [code, setCode] = useState('');
  const [useRecovery, setUseRecovery] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  if (!pendingMfaToken) {
    return <Navigate to="/auth/login" replace />;
  }

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setSubmitting(true);
    try {
      const res = await verifyMfaLoginApi({
        challenge_token: pendingMfaToken,
        code: code.trim(),
        is_recovery_code: useRecovery,
      });
      applyLoginSuccess(res.user, res.csrf_token);
      navigate(from, { replace: true });
    } catch (err) {
      setError(
        err instanceof ApiClientError ? err.message : 'Invalid verification code.'
      );
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <AuthShell
      title="Two-factor verification"
      description={
        useRecovery
          ? 'Enter one of your single-use recovery codes to complete sign-in.'
          : 'Enter the 6-digit code from Google Authenticator, Microsoft Authenticator, or Authy.'
      }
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
          <Label htmlFor="mfa-code">
            {useRecovery ? 'Recovery code' : '6-digit verification code'}
          </Label>
          <Input
            id="mfa-code"
            autoComplete="one-time-code"
            required
            value={code}
            onChange={(e) => setCode(e.target.value)}
            placeholder={useRecovery ? 'XXXX-XXXX-XXXX' : '123456'}
            className="font-mono tracking-widest"
          />
        </div>

        <Button type="submit" className="w-full" disabled={submitting}>
          {submitting && <Loader2 className="h-4 w-4 animate-spin" />}
          Verify &amp; continue
        </Button>

        <button
          type="button"
          onClick={() => {
            setUseRecovery((v) => !v);
            setCode('');
            setError(null);
          }}
          className="block w-full text-center text-xs font-medium text-primary hover:underline"
        >
          {useRecovery ? 'Use authenticator app code instead' : 'Use a single-use recovery code'}
        </button>

        <div className="pt-2 text-center text-xs text-muted-foreground">
          <Link to="/auth/login" className="hover:underline">
            Back to sign in
          </Link>
        </div>
      </form>
    </AuthShell>
  );
}
