import { useQuery } from '@tanstack/react-query';
import { toast } from 'sonner';
import { Copy, ExternalLink, Plug, RefreshCw, ShieldAlert } from 'lucide-react';
import { listIntegrations } from '@/services/audit.service';
import { queryKeys } from '@/hooks/queryKeys';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { IntegrationStatusBadge } from '@/components/StatusBadges';
import { ErrorState, LoadingCards, PageHeader } from '@/components/StateViews';
import { formatDateTime, formatEnumLabel } from '@/utils/format';

const SUPPORTED_AGENTS = [
  {
    type: 'CLAUDE_CODE',
    name: 'Claude Code',
    description:
      'Intercepts PreToolUse and PostToolUse hook invocations through the local agamotto-hook binary.',
    endpoint: 'POST /api/v1/hooks/claude-code',
    snippet: `{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "*",
        "hooks": [{ "type": "command", "command": "agamotto-hook --agent claude-code --phase pre" }]
      }
    ]
  }
}`,
    docsUrl: 'https://docs.anthropic.com/en/docs/claude-code/hooks',
  },
  {
    type: 'ANTIGRAVITY',
    name: 'Antigravity',
    description:
      'Connects agent tool executions and file provenance events to Agamotto verification endpoints.',
    endpoint: 'POST /api/v1/hooks/antigravity',
    snippet: `agamotto-hook --agent antigravity \\
  --server http://127.0.0.1:8000 \\
  --workspace "$PWD"`,
    docsUrl: 'https://ai.google.dev',
  },
];

export function IntegrationsPage() {
  const integrationsQuery = useQuery({
    queryKey: queryKeys.integrations,
    queryFn: ({ signal }) => listIntegrations({ page: 1, limit: 100 }, signal),
  });

  const copySnippet = async (text: string) => {
    try {
      await navigator.clipboard.writeText(text);
      toast.success('Setup snippet copied to clipboard');
    } catch {
      toast.error('Clipboard access denied');
    }
  };

  const registered = integrationsQuery.data?.data ?? [];

  return (
    <div className="space-y-6">
      <PageHeader
        title="Integrations"
        description="Supported coding agent hooks and registered server integration records. Installations must be completed in your local CLI environment."
        actions={
          <Button variant="outline" size="sm" onClick={() => void integrationsQuery.refetch()}>
            <RefreshCw className={`h-3.5 w-3.5 ${integrationsQuery.isFetching ? 'animate-spin' : ''}`} />
            Refresh
          </Button>
        }
      />

      {/* Setup Cards for Claude Code & Antigravity */}
      <div className="grid gap-4 lg:grid-cols-2">
        {SUPPORTED_AGENTS.map((agent) => {
          const match = registered.find((r) => r.agent_type === agent.type);
          return (
            <Card key={agent.type} className="flex flex-col">
              <CardHeader className="flex flex-row items-start justify-between gap-3 space-y-0">
                <div className="flex items-center gap-3">
                  <div className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-accent text-primary">
                    <Plug className="h-5 w-5" />
                  </div>
                  <div>
                    <CardTitle>{agent.name}</CardTitle>
                    <CardDescription className="mt-0.5 font-mono text-[11px]">
                      {agent.endpoint}
                    </CardDescription>
                  </div>
                </div>
                {match ? (
                  <IntegrationStatusBadge status={match.status} />
                ) : (
                  <Badge variant="outline">Not registered</Badge>
                )}
              </CardHeader>
              <CardContent className="flex-1 flex flex-col gap-4">
                <p className="text-xs text-muted-foreground leading-relaxed">
                  {agent.description}
                </p>

                <div className="space-y-1.5">
                  <div className="flex items-center justify-between">
                    <span className="text-[11px] font-semibold text-foreground">
                      Local setup snippet
                    </span>
                    <Button
                      variant="ghost"
                      size="sm"
                      className="h-7 text-[11px]"
                      onClick={() => void copySnippet(agent.snippet)}
                    >
                      <Copy className="h-3 w-3" />
                      Copy
                    </Button>
                  </div>
                  <pre className="overflow-x-auto rounded-lg border border-border bg-muted/45 p-3 font-mono text-[11px] leading-relaxed">
                    {agent.snippet}
                  </pre>
                </div>

                {match && (
                  <div className="rounded-lg border border-border/70 bg-muted/25 p-3 space-y-2 text-[11px]">
                    <div className="flex items-center justify-between">
                      <span className="font-semibold text-foreground">Registered hook mechanism</span>
                      <span className="font-mono text-muted-foreground">{match.hook_mechanism}</span>
                    </div>
                    <div>
                      <span className="font-semibold text-foreground">Fail-closed guarantee: </span>
                      <span className="text-muted-foreground">{match.fail_closed_guarantees}</span>
                    </div>
                    {match.known_limitations.length > 0 && (
                      <div className="flex items-start gap-1.5 text-[#9E6B15] dark:text-[#F0BA63]">
                        <ShieldAlert className="h-3.5 w-3.5 shrink-0 mt-0.5" />
                        <span>{match.known_limitations.join(' · ')}</span>
                      </div>
                    )}
                  </div>
                )}

                <div className="mt-auto pt-2 flex items-center justify-between border-t border-border/60">
                  <span className="text-[11px] text-muted-foreground">
                    {match
                      ? `Updated ${formatDateTime(match.updated_at)}`
                      : 'Configure locally to register'}
                  </span>
                  <Button variant="outline" size="sm" asChild>
                    <a href={agent.docsUrl} target="_blank" rel="noreferrer">
                      Documentation
                      <ExternalLink className="h-3 w-3" />
                    </a>
                  </Button>
                </div>
              </CardContent>
            </Card>
          );
        })}
      </div>

      {/* Full Registered List */}
      <div className="space-y-3">
        <h2 className="text-sm font-semibold text-foreground">Registered server integrations</h2>
        {integrationsQuery.isLoading ? (
          <LoadingCards count={2} />
        ) : integrationsQuery.isError ? (
          <ErrorState
            error={integrationsQuery.error}
            onRetry={() => void integrationsQuery.refetch()}
          />
        ) : registered.length === 0 ? (
          <Card className="p-8 text-center text-xs text-muted-foreground">
            No integrations are currently registered on the backend server.
          </Card>
        ) : (
          <div className="grid gap-4 md:grid-cols-2">
            {registered.map((item) => (
              <Card key={item.integration_id} className="p-4 space-y-2.5">
                <div className="flex items-center justify-between gap-2">
                  <div>
                    <div className="text-sm font-semibold">{item.name}</div>
                    <div className="font-mono text-[11px] text-muted-foreground">
                      {formatEnumLabel(item.agent_type)} · {item.workspace_id}
                    </div>
                  </div>
                  <IntegrationStatusBadge status={item.status} />
                </div>
                <div className="flex flex-wrap gap-1.5">
                  {item.supported_events.map((ev) => (
                    <Badge key={ev} variant="secondary" className="text-[10px]">
                      {ev}
                    </Badge>
                  ))}
                </div>
              </Card>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
