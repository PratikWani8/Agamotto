import { useMemo, useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import {
  Activity,
  Radio,
  RefreshCw,
  Search,
  Trash2,
  Wifi,
  WifiOff,
} from 'lucide-react';
import { listAuditEvents } from '@/services/audit.service';
import { listDecisions } from '@/services/decisions.service';
import { useRealtime } from '@/hooks/RealtimeContext';
import { useSettings } from '@/hooks/SettingsContext';
import { queryKeys } from '@/hooks/queryKeys';
import type { AuditCategory, AuditEvent, DecisionAction, RiskLevel, TaintState } from '@/types/api';
import { Card } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Input } from '@/components/ui/controls';
import { NativeSelect, Switch } from '@/components/ui/interactive';
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from '@/components/ui/overlay';
import {
  PaginationBar,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
  TableWrapper,
} from '@/components/ui/table';
import { DecisionBadge, RiskBadge, TaintBadge } from '@/components/StatusBadges';
import { DetailRow, EmptyState, ErrorState, LoadingTable, PageHeader } from '@/components/StateViews';
import { formatDateTime, formatEnumLabel, truncateId } from '@/utils/format';

interface LiveRow {
  id: string;
  timestamp: string;
  source: 'ws' | 'ledger';
  agentId: string | null;
  sessionId: string | null;
  operation: string;
  risk: RiskLevel | null;
  taint: TaintState | null;
  decision: DecisionAction | null;
  summary: string;
  category: string;
  raw: unknown;
}

export function LiveMonitoringPage() {
  const { wsStatus, liveEvents, lastEventAt, clearLiveEvents, reconnectWs } = useRealtime();
  const { settings, updateSettings } = useSettings();

  const [search, setSearch] = useState('');
  const [decisionFilter, setDecisionFilter] = useState<string>('ALL');
  const [categoryFilter, setCategoryFilter] = useState<string>('ALL');
  const [page, setPage] = useState(1);
  const [selected, setSelected] = useState<LiveRow | null>(null);
  const limit = 15;

  const auditQuery = useQuery({
    queryKey: queryKeys.auditEvents({
      page,
      limit,
      decision: decisionFilter !== 'ALL' ? decisionFilter : undefined,
      category: categoryFilter !== 'ALL' ? categoryFilter : undefined,
    }),
    queryFn: ({ signal }) =>
      listAuditEvents(
        {
          page,
          limit,
          decision: decisionFilter !== 'ALL' ? (decisionFilter as DecisionAction) : undefined,
          category: categoryFilter !== 'ALL' ? (categoryFilter as AuditCategory) : undefined,
        },
        signal
      ),
    refetchInterval: settings.autoRefreshLive ? settings.liveRefreshIntervalMs : false,
  });

  const decisionsQuery = useQuery({
    queryKey: queryKeys.decisions(1, 100),
    queryFn: ({ signal }) => listDecisions({ page: 1, limit: 100 }, signal),
    enabled: auditQuery.isSuccess,
    retry: false,
  });

  const decisionMap = useMemo(() => {
    const map = new Map<string, { risk: RiskLevel; taint: TaintState; action: DecisionAction }>();
    for (const d of decisionsQuery.data?.data ?? []) {
      map.set(d.decision_id, {
        risk: d.risk_level,
        taint: d.taint_state,
        action: d.action,
      });
    }
    return map;
  }, [decisionsQuery.data]);

  const wsRows = useMemo<LiveRow[]>(() => {
    return liveEvents.map((evt, idx) => {
      const data = evt.data ?? {};
      const decision =
        typeof data.action === 'string'
          ? (data.action as DecisionAction)
          : null;
      const taint =
        typeof data.taint_state === 'string'
          ? (data.taint_state as TaintState)
          : evt.event.includes('tainted')
            ? 'TAINTED'
            : null;
      const risk = typeof data.risk_level === 'string' ? (data.risk_level as RiskLevel) : null;
      return {
        id: `ws-${evt.timestamp}-${idx}`,
        timestamp: evt.timestamp,
        source: 'ws',
        agentId: typeof data.agent_id === 'string' ? data.agent_id : null,
        sessionId: typeof data.session_id === 'string' ? data.session_id : null,
        operation:
          typeof data.operation === 'string' ? formatEnumLabel(data.operation) : evt.event,
        risk,
        taint,
        decision,
        summary:
          typeof data.explanation === 'string'
            ? data.explanation
            : typeof data.relative_path === 'string'
              ? data.relative_path
              : evt.event,
        category: evt.event,
        raw: evt,
      };
    });
  }, [liveEvents]);

  const ledgerRows = useMemo<LiveRow[]>(() => {
    const events: AuditEvent[] = auditQuery.data?.data ?? [];
    return events.map((evt) => {
      const decisionMeta = evt.decision_id ? decisionMap.get(evt.decision_id) : undefined;
      const metaTaint =
        typeof evt.metadata?.taint_state === 'string'
          ? (evt.metadata.taint_state as TaintState)
          : null;
      const metaRisk =
        typeof evt.metadata?.risk_level === 'string'
          ? (evt.metadata.risk_level as RiskLevel)
          : null;

      return {
        id: evt.event_id,
        timestamp: evt.timestamp,
        source: 'ledger',
        agentId: evt.agent_id,
        sessionId: evt.session_id,
        operation: evt.operation ? formatEnumLabel(evt.operation) : evt.event_type,
        risk: decisionMeta?.risk ?? metaRisk,
        taint: decisionMeta?.taint ?? metaTaint ?? (evt.category === 'TAINT' ? 'TAINTED' : null),
        decision: evt.decision_action ?? decisionMeta?.action ?? null,
        summary: evt.summary,
        category: evt.category,
        raw: evt,
      };
    });
  }, [auditQuery.data, decisionMap]);

  const filteredLedgerRows = useMemo(() => {
    const q = search.trim().toLowerCase();
    if (!q) return ledgerRows;
    return ledgerRows.filter(
      (r) =>
        (r.agentId ?? '').toLowerCase().includes(q) ||
        (r.sessionId ?? '').toLowerCase().includes(q) ||
        r.operation.toLowerCase().includes(q) ||
        r.summary.toLowerCase().includes(q)
    );
  }, [ledgerRows, search]);

  return (
    <div className="space-y-6">
      <PageHeader
        title="Live Monitoring"
        description="Real-time WebSocket stream paired with persisted audit ledger events."
        actions={
          <>
            <Badge
              variant={
                wsStatus === 'connected'
                  ? 'success'
                  : wsStatus === 'connecting' || wsStatus === 'reconnecting'
                    ? 'warning'
                    : 'danger'
              }
              className="py-1 px-3"
            >
              {wsStatus === 'connected' ? (
                <Wifi className="h-3 w-3" />
              ) : (
                <WifiOff className="h-3 w-3" />
              )}
              WS: {wsStatus}
            </Badge>
            <Button variant="outline" size="sm" onClick={reconnectWs}>
              <Radio className="h-3.5 w-3.5" />
              Reconnect
            </Button>
            <Button variant="outline" size="sm" onClick={() => void auditQuery.refetch()}>
              <RefreshCw className={`h-3.5 w-3.5 ${auditQuery.isFetching ? 'animate-spin' : ''}`} />
              Refresh
            </Button>
          </>
        }
      />

      {/* Live WebSocket Buffer */}
      <Card className="p-4 space-y-3">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-2 text-xs font-semibold">
            <span
              className={`h-2 w-2 rounded-full ${
                wsStatus === 'connected' ? 'bg-[#229B70] animate-pulse' : 'bg-[#777483]'
              }`}
            />
            Live WebSocket Stream ({wsRows.length})
            {lastEventAt && (
              <span className="font-normal text-muted-foreground">
                · Last frame: {formatDateTime(lastEventAt)}
              </span>
            )}
          </div>
          <div className="flex items-center gap-3">
            <label className="flex items-center gap-2 text-xs text-muted-foreground cursor-pointer">
              <Switch
                checked={settings.autoRefreshLive}
                onCheckedChange={(checked) => updateSettings({ autoRefreshLive: checked })}
              />
              Auto-refresh ledger
            </label>
            {wsRows.length > 0 && (
              <Button variant="ghost" size="sm" onClick={clearLiveEvents}>
                <Trash2 className="h-3.5 w-3.5" />
                Clear stream
              </Button>
            )}
          </div>
        </div>

        {wsRows.length > 0 && (
          <div className="flex gap-2 overflow-x-auto pb-1">
            {wsRows.slice(0, 8).map((row) => (
              <button
                key={row.id}
                onClick={() => setSelected(row)}
                className="min-w-[220px] shrink-0 rounded-lg border border-border bg-muted/30 px-3 py-2 text-left text-xs transition-colors hover:border-primary/40 hover:bg-accent/50"
              >
                <div className="flex items-center justify-between gap-2">
                  <span className="font-mono text-[10px] font-semibold text-primary truncate">
                    {row.category}
                  </span>
                  {row.decision && <DecisionBadge action={row.decision} />}
                </div>
                <div className="mt-1 truncate text-foreground">{row.summary}</div>
                <div className="mt-0.5 text-[10px] text-muted-foreground">
                  {formatDateTime(row.timestamp)}
                </div>
              </button>
            ))}
          </div>
        )}
      </Card>

      {/* Filters */}
      <Card className="p-4">
        <div className="flex flex-col gap-3 md:flex-row md:items-center">
          <div className="relative flex-1">
            <Search className="absolute left-3 top-1/2 -translate-y-1/2 h-3.5 w-3.5 text-muted-foreground" />
            <Input
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Filter by agent ID, session ID, operation, or summary…"
              className="pl-9"
            />
          </div>
          <NativeSelect
            aria-label="Filter by decision"
            value={decisionFilter}
            onChange={(e) => {
              setDecisionFilter(e.target.value);
              setPage(1);
            }}
          >
            <option value="ALL">All Decisions</option>
            <option value="ACT">ACT</option>
            <option value="ASK">ASK</option>
            <option value="REFUSE">REFUSE</option>
          </NativeSelect>
          <NativeSelect
            aria-label="Filter by category"
            value={categoryFilter}
            onChange={(e) => {
              setCategoryFilter(e.target.value);
              setPage(1);
            }}
          >
            <option value="ALL">All Categories</option>
            <option value="AGENT">Agent</option>
            <option value="SESSION">Session</option>
            <option value="SOURCE">Source</option>
            <option value="TAINT">Taint</option>
            <option value="LINEAGE">Lineage</option>
            <option value="DECISION">Decision</option>
            <option value="APPROVAL">Approval</option>
            <option value="SECURITY">Security</option>
          </NativeSelect>
        </div>
      </Card>

      {/* Ledger Table */}
      {auditQuery.isLoading ? (
        <LoadingTable rows={8} />
      ) : auditQuery.isError ? (
        <ErrorState error={auditQuery.error} onRetry={() => void auditQuery.refetch()} />
      ) : filteredLedgerRows.length === 0 ? (
        <EmptyState
          icon={<Activity className="h-5 w-5" />}
          title="No monitoring events found"
          description="No ledger records matched your current filters."
        />
      ) : (
        <Card className="overflow-hidden">
          <TableWrapper>
            <TableHeader>
              <TableRow>
                <TableHead>Timestamp</TableHead>
                <TableHead>Agent</TableHead>
                <TableHead>Session ID</TableHead>
                <TableHead>Operation</TableHead>
                <TableHead>Risk</TableHead>
                <TableHead>Taint</TableHead>
                <TableHead>Decision</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {filteredLedgerRows.map((row) => (
                <TableRow
                  key={row.id}
                  onClick={() => setSelected(row)}
                  className="cursor-pointer"
                >
                  <TableCell className="whitespace-nowrap text-muted-foreground tabular-nums">
                    {formatDateTime(row.timestamp)}
                  </TableCell>
                  <TableCell className="font-mono">{truncateId(row.agentId, 18)}</TableCell>
                  <TableCell className="font-mono text-muted-foreground">
                    {truncateId(row.sessionId, 14)}
                  </TableCell>
                  <TableCell>
                    <div className="font-medium text-foreground">{row.operation}</div>
                    <div className="text-[11px] text-muted-foreground max-w-[260px] truncate">
                      {row.summary}
                    </div>
                  </TableCell>
                  <TableCell>{row.risk ? <RiskBadge risk={row.risk} /> : '—'}</TableCell>
                  <TableCell>{row.taint ? <TaintBadge state={row.taint} /> : '—'}</TableCell>
                  <TableCell>
                    {row.decision ? <DecisionBadge action={row.decision} /> : <Badge variant="outline">{formatEnumLabel(row.category)}</Badge>}
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </TableWrapper>
          {auditQuery.data?.meta && (
            <PaginationBar
              page={auditQuery.data.meta.page}
              limit={auditQuery.data.meta.limit}
              total={auditQuery.data.meta.total}
              onPageChange={setPage}
            />
          )}
        </Card>
      )}

      {/* Event Detail Drawer */}
      <Sheet open={Boolean(selected)} onOpenChange={(o) => !o && setSelected(null)}>
        <SheetContent>
          <SheetHeader>
            <SheetTitle>Event details</SheetTitle>
            <SheetDescription>
              Source: {selected?.source === 'ws' ? 'Live WebSocket frame' : 'Persisted audit ledger'}
            </SheetDescription>
          </SheetHeader>
          {selected && (
            <div className="flex-1 overflow-y-auto p-6 space-y-5">
              <div className="flex flex-wrap gap-2">
                {selected.decision && <DecisionBadge action={selected.decision} />}
                {selected.taint && <TaintBadge state={selected.taint} />}
                {selected.risk && <RiskBadge risk={selected.risk} />}
              </div>
              <dl>
                <DetailRow label="Event ID" value={selected.id} mono />
                <DetailRow label="Timestamp" value={formatDateTime(selected.timestamp)} />
                <DetailRow label="Category" value={selected.category} />
                <DetailRow label="Agent ID" value={selected.agentId} mono />
                <DetailRow label="Session ID" value={selected.sessionId} mono />
                <DetailRow label="Operation" value={selected.operation} />
                <DetailRow label="Summary" value={selected.summary} />
              </dl>
              <div className="space-y-1.5">
                <div className="text-xs font-semibold text-foreground">Raw payload</div>
                <pre className="max-h-72 overflow-auto rounded-lg border border-border bg-muted/50 p-3 text-[11px] font-mono leading-relaxed">
                  {JSON.stringify(selected.raw, null, 2)}
                </pre>
              </div>
            </div>
          )}
        </SheetContent>
      </Sheet>
    </div>
  );
}
