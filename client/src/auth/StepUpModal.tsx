import { useState } from 'react';
import { Loader2, ShieldAlert, ShieldCheck } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input, Label } from '@/components/ui/controls';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/overlay';
import { ApiClientError } from '@/services/api';
import { stepUpApi } from './auth.service';
import { useAuth } from './AuthContext';

export function StepUpModal({
  open,
  onOpenChange,
  onVerified,
  actionLabel = 'this critical operation',
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onVerified: () => void;
  actionLabel?: string;
}) {
  const { user, applyStepUp } = useAuth();
  const [password, setPassword] = useState('');
  const [mfaCode, setMfaCode] = useState('');
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setSubmitting(true);
    try {
      const res = await stepUpApi(password, user?.mfa_enabled ? mfaCode.trim() : undefined);
      applyStepUp(res.expires_at);
      setPassword('');
      setMfaCode('');
      onOpenChange(false);
      onVerified();
    } catch (err) {
      setError(err instanceof ApiClientError ? err.message : 'Verification failed.');
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle className="flex items-center gap-2">
            <ShieldCheck className="h-4 w-4 text-primary" />
            Step-up verification required
          </DialogTitle>
          <DialogDescription>
            Confirm your identity before performing {actionLabel}.
          </DialogDescription>
        </DialogHeader>

        <form onSubmit={handleSubmit} className="space-y-4">
          {error && (
            <div
              role="alert"
              className="flex items-start gap-2 rounded-lg border border-[#D9535D]/30 bg-[#D9535D]/10 px-3 py-2 text-xs text-[#B4333D] dark:text-[#F17E87]"
            >
              <ShieldAlert className="mt-0.5 h-4 w-4 shrink-0" />
              <span>{error}</span>
            </div>
          )}

          <div className="space-y-1.5">
            <Label htmlFor="stepup-pwd">Current password</Label>
            <Input
              id="stepup-pwd"
              type="password"
              required
              autoComplete="current-password"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
            />
          </div>

          {user?.mfa_enabled && (
            <div className="space-y-1.5">
              <Label htmlFor="stepup-mfa">6-digit MFA code</Label>
              <Input
                id="stepup-mfa"
                required
                autoComplete="one-time-code"
                value={mfaCode}
                onChange={(e) => setMfaCode(e.target.value)}
                placeholder="123456"
                className="font-mono tracking-widest"
              />
            </div>
          )}

          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => onOpenChange(false)}>
              Cancel
            </Button>
            <Button type="submit" disabled={submitting}>
              {submitting && <Loader2 className="h-4 w-4 animate-spin" />}
              Verify &amp; continue
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
