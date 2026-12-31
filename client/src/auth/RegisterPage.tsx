import { useMemo, useState } from 'react';
import { Link, useNavigate } from 'react-router-dom';
import { Eye, EyeOff, Loader2, ShieldAlert } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input, Label } from '@/components/ui/controls';
import { ApiClientError } from '@/services/api';
import { loginApi, registerApi } from './auth.service';
import { useAuth } from './AuthContext';
import { AuthShell } from './AuthShell';

function evaluateStrength(password: string) {
  let score = 0;
  if (password.length >= 12) score += 1;
  if (password.length >= 16) score += 1;
  const classes = [
    /[a-z]/.test(password),
    /[A-Z]/.test(password),
    /[0-9]/.test(password),
    /[^A-Za-z0-9]/.test(password),
  ].filter(Boolean).length;
  if (classes >= 3) score += 1;
  if (classes === 4 && password.length >= 14) score += 1;
  const labels = ['Too weak', 'Weak', 'Fair', 'Strong', 'Very strong'];
  const colors = ['#D9535D', '#D9535D', '#D99A38', '#229B70', '#229B70'];
  return { score, label: labels[score], color: colors[score] };
}

export function RegisterPage() {
  const navigate = useNavigate();
  const { applyLoginSuccess, setPendingMfaToken } = useAuth();
  const [displayName, setDisplayName] = useState('');
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [confirm, setConfirm] = useState('');
  const [showPassword, setShowPassword] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const strength = useMemo(() => evaluateStrength(password), [password]);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    if (password.length < 12) {
      setError('Password must be at least 12 characters long.');
      return;
    }
    if (password !== confirm) {
      setError('Passwords do not match.');
      return;
    }
    setSubmitting(true);
    try {
      await registerApi({
        display_name: displayName.trim(),
        email: email.trim(),
        password,
      });
      const res = await loginApi(email.trim(), password);
      if (res.mfa_required && res.mfa_challenge_token) {
        setPendingMfaToken(res.mfa_challenge_token);
        navigate('/auth/mfa', { state: { from: '/dashboard' }, replace: true });
        return;
      }
      if (res.user && res.csrf_token) {
        applyLoginSuccess(res.user, res.csrf_token);
        navigate('/dashboard', { replace: true });
        return;
      }
      navigate('/auth/login', { replace: true });
    } catch (err) {
      setError(
        err instanceof ApiClientError ? err.message : 'Unable to create account.'
      );
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <AuthShell
      title="Create an account"
      description="Provision a local Agamotto console account. Minimum 12-character strong password required."
      backTo="/auth/login"
      backLabel="Back to sign in"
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
          <Label htmlFor="reg-name">Full name</Label>
          <Input
            id="reg-name"
            required
            value={displayName}
            onChange={(e) => setDisplayName(e.target.value)}
            placeholder="Alex Rivera"
          />
        </div>

        <div className="space-y-1.5">
          <Label htmlFor="reg-email">Email address</Label>
          <Input
            id="reg-email"
            type="email"
            autoComplete="email"
            required
            value={email}
            onChange={(e) => setEmail(e.target.value)}
            placeholder="alex@company.com"
          />
        </div>

        <div className="space-y-1.5">
          <Label htmlFor="reg-password">Password</Label>
          <div className="relative">
            <Input
              id="reg-password"
              type={showPassword ? 'text' : 'password'}
              autoComplete="new-password"
              required
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              className="pr-10"
              placeholder="At least 12 characters"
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
          {password && (
            <div className="space-y-1 pt-1">
              <div className="flex gap-1">
                {[0, 1, 2, 3].map((idx) => (
                  <span
                    key={idx}
                    className="h-1 flex-1 rounded-full transition-colors"
                    style={{
                      backgroundColor: idx < strength.score ? strength.color : 'var(--ag-border)',
                    }}
                  />
                ))}
              </div>
              <div className="text-[11px] font-medium" style={{ color: strength.color }}>
                {strength.label}
              </div>
            </div>
          )}
        </div>

        <div className="space-y-1.5">
          <Label htmlFor="reg-confirm">Confirm password</Label>
          <Input
            id="reg-confirm"
            type={showPassword ? 'text' : 'password'}
            autoComplete="new-password"
            required
            value={confirm}
            onChange={(e) => setConfirm(e.target.value)}
            placeholder="Re-enter password"
          />
        </div>

        <Button type="submit" className="w-full" disabled={submitting}>
          {submitting && <Loader2 className="h-4 w-4 animate-spin" />}
          Create account
        </Button>
      </form>

      <p className="mt-5 text-center text-xs text-muted-foreground">
        Already have an account?{' '}
        <Link to="/auth/login" className="font-medium text-primary hover:underline">
          Sign in
        </Link>
      </p>
    </AuthShell>
  );
}
