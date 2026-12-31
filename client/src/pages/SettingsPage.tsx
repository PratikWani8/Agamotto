import { useEffect } from 'react';
import { useForm } from 'react-hook-form';
import { zodResolver } from '@hookform/resolvers/zod';
import { z } from 'zod';
import { toast } from 'sonner';
import { CheckCircle2, RefreshCw, RotateCcw, Save, ServerOff } from 'lucide-react';
import { useSettings } from '@/hooks/SettingsContext';
import { useRealtime } from '@/hooks/RealtimeContext';
import {
  DEFAULT_API_BASE_URL,
  DEFAULT_WS_URL,
  type ThemeMode,
} from '@/utils/settings';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Input, Label } from '@/components/ui/controls';
import { NativeSelect, Switch } from '@/components/ui/interactive';
import { PageHeader } from '@/components/StateViews';

const settingsSchema = z.object({
  displayName: z.string().trim().min(1, 'Display name is required').max(60),
  reviewerEmail: z.string().trim().email('Enter a valid email address'),
  defaultWorkspace: z.string().trim().max(200),
  theme: z.enum(['light', 'dark', 'system']),
  autoRefreshLive: z.boolean(),
  liveRefreshIntervalMs: z.coerce.number().min(3000).max(120000),
  notifyOnRefuse: z.boolean(),
  notifyOnApproval: z.boolean(),
  notifyOnTaint: z.boolean(),
  apiBaseUrlOverride: z.string().trim(),
  wsUrlOverride: z.string().trim(),
  apiAuthToken: z.string().trim(),
});

type SettingsFormValues = z.infer<typeof settingsSchema>;

export function SettingsPage() {
  const { settings, updateSettings, resetSettings } = useSettings();
  const { health, backendConnected, wsStatus, refetchHealth, reconnectWs } = useRealtime();

  const form = useForm<SettingsFormValues>({
    resolver: zodResolver(settingsSchema),
    defaultValues: settings,
  });

  useEffect(() => {
    form.reset(settings);
  }, [settings, form]);

  const onSubmit = form.handleSubmit((values) => {
    updateSettings({
      ...values,
      theme: values.theme as ThemeMode,
    });
    toast.success('Console preferences saved locally');
  });

  const handleTestConnection = () => {
    refetchHealth();
    reconnectWs();
    toast.info('Re-verifying backend /health and WebSocket connection…');
  };

  return (
    <div className="space-y-6">
      <PageHeader
        title="Settings"
        description="Configure operator identity, workspace defaults, appearance, notifications, and server connection."
        actions={
          <Button
            variant="outline"
            size="sm"
            onClick={() => {
              resetSettings();
              toast.info('Settings restored to defaults');
            }}
          >
            <RotateCcw className="h-3.5 w-3.5" />
            Reset defaults
          </Button>
        }
      />

      {/* Live Diagnostics Card */}
      <Card
        className={`p-4 flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between border ${
          backendConnected
            ? 'border-[#229B70]/30 bg-[#229B70]/5'
            : 'border-[#D9535D]/30 bg-[#D9535D]/5'
        }`}
      >
        <div className="flex items-start gap-3">
          {backendConnected ? (
            <CheckCircle2 className="h-5 w-5 text-[#229B70] shrink-0 mt-0.5" />
          ) : (
            <ServerOff className="h-5 w-5 text-[#D9535D] shrink-0 mt-0.5" />
          )}
          <div className="text-xs space-y-0.5">
            <div className="font-semibold text-foreground">
              {backendConnected
                ? `Connected to ${health?.service ?? 'agamotto'} (${health?.status})`
                : 'Backend server unreachable'}
            </div>
            <div className="text-muted-foreground">
              Security Engine: <strong className="text-foreground">{health?.security_engine ?? 'unknown'}</strong> · Database:{' '}
              <strong className="text-foreground">{health?.database ?? 'unknown'}</strong> · WebSocket:{' '}
              <strong className="text-foreground">{wsStatus}</strong>
            </div>
          </div>
        </div>
        <Button variant="outline" size="sm" onClick={handleTestConnection}>
          <RefreshCw className="h-3.5 w-3.5" />
          Verify connection
        </Button>
      </Card>

      <form onSubmit={onSubmit} className="space-y-6">
        <div className="grid gap-6 lg:grid-cols-2">
          {/* Operator & Workspace */}
          <Card>
            <CardHeader>
              <CardTitle>Workspace & operator</CardTitle>
              <CardDescription>Default identity used when recording human approvals</CardDescription>
            </CardHeader>
            <CardContent className="space-y-4">
              <div className="space-y-1.5">
                <Label htmlFor="displayName">Display name</Label>
                <Input id="displayName" {...form.register('displayName')} />
                {form.formState.errors.displayName && (
                  <p className="text-[11px] text-[#D9535D]">
                    {form.formState.errors.displayName.message}
                  </p>
                )}
              </div>
              <div className="space-y-1.5">
                <Label htmlFor="reviewerEmail">Reviewer email / ID</Label>
                <Input id="reviewerEmail" type="email" {...form.register('reviewerEmail')} />
                {form.formState.errors.reviewerEmail && (
                  <p className="text-[11px] text-[#D9535D]">
                    {form.formState.errors.reviewerEmail.message}
                  </p>
                )}
              </div>
              <div className="space-y-1.5">
                <Label htmlFor="defaultWorkspace">Default workspace filter (optional)</Label>
                <Input
                  id="defaultWorkspace"
                  placeholder="e.g. agamotto-core"
                  {...form.register('defaultWorkspace')}
                />
              </div>
            </CardContent>
          </Card>

          {/* Appearance & Polling */}
          <Card>
            <CardHeader>
              <CardTitle>Appearance & live refresh</CardTitle>
              <CardDescription>Theme mode and monitoring polling preferences</CardDescription>
            </CardHeader>
            <CardContent className="space-y-4">
              <div className="space-y-1.5">
                <Label htmlFor="theme">Theme</Label>
                <NativeSelect id="theme" className="w-full" {...form.register('theme')}>
                  <option value="light">Light (Agamotto default)</option>
                  <option value="dark">Dark</option>
                  <option value="system">System preference</option>
                </NativeSelect>
              </div>
              <div className="space-y-1.5">
                <Label htmlFor="interval">Live monitoring refresh interval (ms)</Label>
                <Input
                  id="interval"
                  type="number"
                  min={3000}
                  max={120000}
                  step={1000}
                  {...form.register('liveRefreshIntervalMs')}
                />
              </div>
              <label className="flex items-center justify-between rounded-lg border border-border px-3 py-2.5 cursor-pointer">
                <div>
                  <div className="text-xs font-medium">Auto-refresh audit table</div>
                  <div className="text-[11px] text-muted-foreground">
                    Periodically synchronize Live Monitoring ledger rows
                  </div>
                </div>
                <Switch
                  checked={form.watch('autoRefreshLive')}
                  onCheckedChange={(v) => form.setValue('autoRefreshLive', v)}
                />
              </label>
            </CardContent>
          </Card>
        </div>

        {/* Notifications */}
        <Card>
          <CardHeader>
            <CardTitle>Notification preferences</CardTitle>
            <CardDescription>Control in-console alerts triggered by live WebSocket events</CardDescription>
          </CardHeader>
          <CardContent className="grid gap-3 sm:grid-cols-3">
            <label className="flex items-center justify-between rounded-lg border border-border p-3 cursor-pointer">
              <span className="text-xs font-medium">Refused operations</span>
              <Switch
                checked={form.watch('notifyOnRefuse')}
                onCheckedChange={(v) => form.setValue('notifyOnRefuse', v)}
              />
            </label>
            <label className="flex items-center justify-between rounded-lg border border-border p-3 cursor-pointer">
              <span className="text-xs font-medium">Approval requests</span>
              <Switch
                checked={form.watch('notifyOnApproval')}
                onCheckedChange={(v) => form.setValue('notifyOnApproval', v)}
              />
            </label>
            <label className="flex items-center justify-between rounded-lg border border-border p-3 cursor-pointer">
              <span className="text-xs font-medium">Taint propagation</span>
              <Switch
                checked={form.watch('notifyOnTaint')}
                onCheckedChange={(v) => form.setValue('notifyOnTaint', v)}
              />
            </label>
          </CardContent>
        </Card>

        {/* Backend Connection */}
        <Card>
          <CardHeader>
            <CardTitle>Backend connection</CardTitle>
            <CardDescription>
              Leave overrides blank to use environment defaults ({DEFAULT_API_BASE_URL})
            </CardDescription>
          </CardHeader>
          <CardContent className="grid gap-4 md:grid-cols-2">
            <div className="space-y-1.5">
              <Label htmlFor="apiBaseUrlOverride">API base URL override</Label>
              <Input
                id="apiBaseUrlOverride"
                placeholder={DEFAULT_API_BASE_URL}
                className="font-mono text-xs"
                {...form.register('apiBaseUrlOverride')}
              />
            </div>
            <div className="space-y-1.5">
              <Label htmlFor="wsUrlOverride">WebSocket URL override</Label>
              <Input
                id="wsUrlOverride"
                placeholder={DEFAULT_WS_URL}
                className="font-mono text-xs"
                {...form.register('wsUrlOverride')}
              />
            </div>
            <div className="space-y-1.5 md:col-span-2">
              <Label htmlFor="apiAuthToken">Optional API bearer token (stored in browser localStorage)</Label>
              <Input
                id="apiAuthToken"
                type="password"
                placeholder="Only needed if server enforces API_AUTH_TOKEN"
                className="font-mono text-xs"
                {...form.register('apiAuthToken')}
              />
            </div>
          </CardContent>
        </Card>

        <div className="flex justify-end">
          <Button type="submit">
            <Save className="h-4 w-4" />
            Save settings
          </Button>
        </div>
      </form>
    </div>
  );
}
