import { useMemo, useState } from 'react';
import { Link, useSearchParams } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { Bot, Clock, FolderGit2, GitBranch, RefreshCw, ShieldAlert } from 'lucide-react';
import { getAgentSessions, listAgents } from '@/services/agents.service';
import { listSessions } from '@/services/sessions.service';
import { listIntegrations } from '@/services/audit.service';
import { queryKeys } from '@/hooks/queryKeys';
import type { Agent } from '@/types/api';
import { Card } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from '@/components/ui/overlay';
import {
  AgentStatusBadge,
  IntegrationStatusBadge,
  TaintBadge,
} from '@/components/StatusBadges';
import { DetailRow, EmptyState, ErrorState, LoadingCards, PageHeader } from '@/components/StateViews';
import { formatDateTime, formatEnumLabel, formatRelativeTime, truncateId } from '@/utils/format';

export function AgentsPage() {
  const [searchParams, setSearchParams] = useSearchParams();
  const selectedId = searchParams.get('selected');
  const [typeFilter, setTypeFilter] = useState<string>('ALL');

  const agentsQuery = useQuery({
    queryKey: queryKeys.agents(1, 100),
    queryFn: ({ signal }) => listAgents({ page: 1, limit: 100 }, signal),
  });

  const sessionsQuery = useQuery({
    queryKey: queryKeys.sessions(1, 200),
    queryFn: ({ signal }) => listSessions({ page: 1, limit: 200 }, signal),
    enabled: agentsQuery.isSuccess,
    retry: false,
  });

  const integrationsQuery = useQuery({
    queryKey: queryKeys.integrations,
    queryFn: ({ signal }) => listIntegrations({ page: 1, limit: 100 }, signal),
    enabled: agentsQuery.isSuccess,
    retry: false,
  });

  const selectedAgent: Agent | null = useMemo(() => {
    if (!selectedId) return null;
    return (agentsQuery.data?.data ?? []).find((a) => a.agent_id === selectedId) ?? null;
  }, [agentsQuery.data, selectedId]);

  const agentSessionsQuery = useQuery({
    queryKey: queryKeys.agentSessions(selectedId ?? ''),
    queryFn: ({ signal }) => getAgentSessions(selectedId!, { page: 1, limit: 50 }, signal),
    enabled: Boolean(selectedId),
  });

  const agents = useMemo(() => {
    const all = agentsQuery.data?.data ?? [];
    if (typeFilter === 'ALL') return all;
    return all.filter((a) => a.agent_type === typeFilter);
  }, [agentsQuery.data, typeFilter]);

  const getAgentMetrics = (agent: Agent) => {
    const sessions = (sessionsQuery.data?.data ?? []).filter((s) => s.agent_id === agent.agent_id);
    const activeSessions = sessions.filter((s) => s.status === 'ACTIVE').length;
    const tainted = sessions.some((s) => s.taint_state === 'TAINTED');
    const integration = (integrationsQuery.data?.data ?? []).find(
      (i) => i.agent_type === agent.agent_type && i.workspace_id === agent.workspace_id
    ) ?? (integrationsQuery.data?.data ?? []).find((i) => i.agent_type === agent.agent_type);
    return { totalSessions: sessions.length, activeSessions, tainted, integration };
  };

  return (
    <div className="space-y-6">
      <PageHeader
        title="AI Agents"
        description="Registered coding agents reporting to Agamotto. Connection state reflects verified backend heartbeats."
        actions={
          <>
            <div className="flex rounded-lg border border-border bg-card p-1 gap-1">
              {['ALL', 'CLAUDE_CODE', 'ANTIGRAVITY', 'CUSTOM'].map((t) => (
                <button
                  key={t}
                  onClick={() => setTypeFilter(t)}
                  className={`rounded-md px-2.5 py-1 text-[11px] font-medium transition-colors ${
                    typeFilter === t
                      ? 'bg-accent text-primary'
                      : 'text-muted-foreground hover:text-foreground'
                  }`}
                >
                  {t === 'ALL' ? 'All' : formatEnumLabel(t)}
                </button>
              ))}
            </div>
            <Button variant="outline" size="sm" onClick={() => void agentsQuery.refetch()}>
              <RefreshCw className={`h-3.5 w-3.5 ${agentsQuery.isFetching ? 'animate-spin' : ''}`} />
              Refresh
            </Button>
          </>
        }
      />

      {agentsQuery.isLoading ? (
        <LoadingCards count={4} />
      ) : agentsQuery.isError ? (
        <ErrorState error={agentsQuery.error} onRetry={() => void agentsQuery.refetch()} />
      ) : agents.length === 0 ? (
        <EmptyState
          icon={<Bot className="h-5 w-5" />}
          title="No registered AI agents"
          description="Connect Claude Code or Antigravity via the hook integration setup to register agents in the ledger."
          action={
            <Button asChild size="sm">
              <Link to="/integrations">View integration setup</Link>
            </Button>
          }
        />
      ) : (
        <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
          {agents.map((agent) => {
            const metrics = getAgentMetrics(agent);
            return (
              <Card
                key={agent.agent_id}
                onClick={() => setSearchParams({ selected: agent.agent_id })}
                className="cursor-pointer p-5 space-y-4 transition-all hover:border-primary/40 hover:shadow-elevated"
              >
                <div className="flex items-start justify-between gap-3">
                  <div className="flex items-center gap-3 min-w-0">
                    <div className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-accent text-primary">
                      <Bot className="h-5 w-5" />
                    </div>
                    <div className="min-w-0">
                      <h3 className="text-sm font-semibold truncate">{agent.name}</h3>
                      <p className="text-[11px] text-muted-foreground">
                        {formatEnumLabel(agent.agent_type)}
                        {agent.version ? ` · v${agent.version}` : ''}
                      </p>
                    </div>
                  </div>
                  <AgentStatusBadge status={agent.status} />
                </div>

                <div className="grid grid-cols-3 gap-2 rounded-lg border border-border/70 bg-muted/30 p-3 text-center">
                  <div>
                    <div className="text-[10px] text-muted-foreground">Active</div>
                    <div className="text-sm font-bold tabular-nums">{metrics.activeSessions}</div>
                  </div>
                  <div>
                    <div className="text-[10px] text-muted-foreground">Sessions</div>
                    <div className="text-sm font-bold tabular-nums">{metrics.totalSessions}</div>
                  </div>
                  <div>
                    <div className="text-[10px] text-muted-foreground">Taint</div>
                    <div className="mt-0.5 flex justify-center">
                      {metrics.tainted ? (
                        <ShieldAlert className="h-4 w-4 text-[#B1676A]" aria-label="Tainted" />
                      ) : (
                        <span className="text-[11px] font-semibold text-[#229B70]">Clean</span>
                      )}
                    </div>
                  </div>
                </div>

                <div className="space-y-2 text-[11px] text-muted-foreground">
                  <div className="flex items-center justify-between gap-2">
                    <span className="flex items-center gap-1.5">
                      <FolderGit2 className="h-3.5 w-3.5" />
                      Workspace
                    </span>
                    <span className="font-mono text-foreground truncate max-w-[170px]">
                      {agent.workspace_id}
                    </span>
                  </div>
                  <div className="flex items-center justify-between gap-2">
                    <span className="flex items-center gap-1.5">
                      <Clock className="h-3.5 w-3.5" />
                      Last activity
                    </span>
                    <span className="text-foreground">{formatRelativeTime(agent.last_seen_at)}</span>
                  </div>
                  <div className="flex items-center justify-between gap-2">
                    <span>Integration</span>
                    {metrics.integration ? (
                      <IntegrationStatusBadge status={metrics.integration.status} />
                    ) : (
                      <Badge variant="outline">Not registered</Badge>
                    )}
                  </div>
                </div>
              </Card>
            );
          })}
        </div>
      )}

      {/* Agent Detail Drawer */}
      <Sheet
        open={Boolean(selectedAgent)}
        onOpenChange={(open) => {
          if (!open) setSearchParams({});
        }}
      >
        <SheetContent>
          <SheetHeader>
            <SheetTitle>{selectedAgent?.name ?? 'Agent details'}</SheetTitle>
            <SheetDescription>
              {selectedAgent ? formatEnumLabel(selectedAgent.agent_type) : ''}
            </SheetDescription>
          </SheetHeader>
          {selectedAgent && (
            <div className="flex-1 overflow-y-auto p-6 space-y-6">
              <div className="flex flex-wrap items-center gap-2">
                <AgentStatusBadge status={selectedAgent.status} />
                <Badge variant="lavender">{formatEnumLabel(selectedAgent.agent_type)}</Badge>
              </div>
              <dl>
                <DetailRow label="Agent ID" value={selectedAgent.agent_id} mono />
                <DetailRow label="Workspace" value={selectedAgent.workspace_id} mono />
                <DetailRow label="Version" value={selectedAgent.version ?? '—'} mono />
                <DetailRow label="Registered" value={formatDateTime(selectedAgent.registered_at)} />
                <DetailRow label="Last seen" value={formatDateTime(selectedAgent.last_seen_at)} />
                <DetailRow
                  label="Capabilities"
                  value={
                    selectedAgent.capabilities.length > 0 ? (
                      <div className="flex flex-wrap gap-1">
                        {selectedAgent.capabilities.map((c) => (
                          <Badge key={c} variant="secondary">
                            {c}
                          </Badge>
                        ))}
                      </div>
                    ) : (
                      'None declared'
                    )
                  }
                />
              </dl>

              <div className="space-y-2.5">
                <div className="flex items-center justify-between">
                  <h4 className="text-xs font-semibold text-foreground">Session history</h4>
                  <Button variant="outline" size="sm" asChild>
                    <Link to={`/lineage?agent_id=${encodeURIComponent(selectedAgent.agent_id)}`}>
                      <GitBranch className="h-3.5 w-3.5" />
                      View lineage
                    </Link>
                  </Button>
                </div>
                {agentSessionsQuery.isLoading ? (
                  <p className="text-xs text-muted-foreground">Loading sessions…</p>
                ) : (agentSessionsQuery.data?.data ?? []).length === 0 ? (
                  <p className="text-xs text-muted-foreground">No sessions recorded for this agent.</p>
                ) : (
                  <div className="space-y-2">
                    {(agentSessionsQuery.data?.data ?? []).map((s) => (
                      <Link
                        key={s.session_id}
                        to={`/sessions?selected=${encodeURIComponent(s.session_id)}`}
                        className="flex items-center justify-between rounded-lg border border-border p-3 text-xs hover:bg-accent/40"
                      >
                        <div className="min-w-0">
                          <div className="font-mono font-medium truncate">
                            {truncateId(s.session_id, 22)}
                          </div>
                          <div className="text-[11px] text-muted-foreground">
                            {formatDateTime(s.started_at)}
                          </div>
                        </div>
                        <TaintBadge state={s.taint_state} />
                      </Link>
                    ))}
                  </div>
                )}
              </div>
            </div>
          )}
        </SheetContent>
      </Sheet>
    </div>
  );
}
