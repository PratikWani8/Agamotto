import { useState } from 'react';
import { Link } from 'react-router-dom';
import { CheckCircle2, Loader2, ShieldAlert } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input, Label } from '@/components/ui/controls';
import { ApiClientError } from '@/services/api';
import { forgotPasswordApi } from './auth.service';
import { AuthShell } from './AuthShell';

export function ForgotPasswordPage() {
  const [email, setEmail] = useState('');
  const [submitting, setSubmitting] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [devToken, setDevToken] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setSubmitting(true);
    try {
      const res = await forgotPasswordApi(email.trim());
      setMessage(res.message);
      setDevToken(res.dev_reset_token ?? null);
    } catch (err) {
      setError(err instanceof ApiClientError ? err.message : 'Unable to process request.');
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <AuthShell
      title="Reset your password"
      description="Enter your account email to receive a single-use, short-lived password reset token."
    >
      {message ? (
        <div className="space-y-4">
          <div className="flex items-start gap-2 rounded-lg border border-[#229B70]/30 bg-[#229B70]/10 px-3 py-3 text-xs text-[#197856] dark:text-[#4ED2A3]">
            <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0" />
            <span>{message}</span>
          </div>

          {devToken && (
            <div className="space-y-1.5 rounded-lg border border-border bg-muted/40 p-3 text-xs">
              <div className="font-semibold text-foreground">
                Local development reset token
              </div>
              <p className="text-[11px] text-muted-foreground">
                No email server is configured in dev mode. This token is never exposed in production.
              </p>
              <code className="block break-all rounded bg-card px-2 py-1.5 font-mono text-[11px]">
                {devToken}
              </code>
              <Link
                to={`/auth/reset-password?token=${encodeURIComponent(devToken)}`}
                className="inline-block pt-1 text-[11px] font-medium text-primary hover:underline"
              >
                Continue to reset password →
              </Link>
            </div>
          )}

          <div className="text-center text-xs">
            <Link to="/auth/login" className="font-medium text-primary hover:underline">
              Back to sign in
            </Link>
          </div>
        </div>
      ) : (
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
            <Label htmlFor="fp-email">Email address</Label>
            <Input
              id="fp-email"
              type="email"
              autoComplete="email"
              required
              value={email}
              onChange={(e) => setEmail(e.target.value)}
              placeholder="operator@company.com"
            />
          </div>

          <Button type="submit" className="w-full" disabled={submitting}>
            {submitting && <Loader2 className="h-4 w-4 animate-spin" />}
            Request reset token
          </Button>

          <div className="text-center text-xs text-muted-foreground">
            <Link to="/auth/login" className="hover:underline">
              Back to sign in
            </Link>
          </div>
        </form>
      )}
    </AuthShell>
  );
}
