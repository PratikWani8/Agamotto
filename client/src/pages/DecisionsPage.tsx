import { useMemo, useState } from 'react';
import { Link } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { GitBranch, RefreshCw, Scale, Search } from 'lucide-react';
import { listDecisions } from '@/services/decisions.service';
import { queryKeys } from '@/hooks/queryKeys';
import type { DecisionRecord } from '@/types/api';
import { Card } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Input } from '@/components/ui/controls';
import { NativeSelect } from '@/components/ui/interactive';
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
import {
  BlastRadiusBadge,
  DecisionBadge,
  RiskBadge,
  TaintBadge,
} from '@/components/StatusBadges';
import { DetailRow, EmptyState, ErrorState, LoadingTable, PageHeader } from '@/components/StateViews';
import { formatDateTime, formatEnumLabel, truncateId } from '@/utils/format';

export function DecisionsPage() {
  const [page, setPage] = useState(1);
  const [search, setSearch] = useState('');
  const [actionFilter, setActionFilter] = useState<string>('ALL');
  const [taintFilter, setTaintFilter] = useState<string>('ALL');
  const [selected, setSelected] = useState<DecisionRecord | null>(null);
  const limit = 20;

  const decisionsQuery = useQuery({
    queryKey: queryKeys.decisions(page, limit),
    queryFn: ({ signal }) => listDecisions({ page, limit }, signal),
  });

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    return (decisionsQuery.data?.data ?? []).filter((d) => {
      if (actionFilter !== 'ALL' && d.action !== actionFilter) return false;
      if (taintFilter !== 'ALL' && d.taint_state !== taintFilter) return false;
      if (!q) return true;
      return (
        d.operation.toLowerCase().includes(q) ||
        d.agent_id.toLowerCase().includes(q) ||
        d.session_id.toLowerCase().includes(q) ||
        d.policy_id.toLowerCase().includes(q) ||
        d.explanation.toLowerCase().includes(q) ||
        (d.target_resource ?? '').toLowerCase().includes(q)
      );
    });
  }, [decisionsQuery.data, search, actionFilter, taintFilter]);

  return (
    <div className="space-y-6">
      <PageHeader
        title="Security Decisions"
        description="Deterministic policy outcomes (ACT, ASK, REFUSE) evaluated against taint state and blast radius."
        actions={
          <Button variant="outline" size="sm" onClick={() => void decisionsQuery.refetch()}>
            <RefreshCw className={`h-3.5 w-3.5 ${decisionsQuery.isFetching ? 'animate-spin' : ''}`} />
            Refresh
          </Button>
        }
      />

      <Card className="p-4">
        <div className="flex flex-col gap-3 sm:flex-row sm:items-center">
          <div className="relative flex-1">
            <Search className="absolute left-3 top-1/2 -translate-y-1/2 h-3.5 w-3.5 text-muted-foreground" />
            <Input
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Search operation, target resource, agent, policy, or explanation…"
              className="pl-9"
            />
          </div>
          <NativeSelect
            aria-label="Filter by decision action"
            value={actionFilter}
            onChange={(e) => setActionFilter(e.target.value)}
          >
            <option value="ALL">All Outcomes</option>
            <option value="ACT">ACT</option>
            <option value="ASK">ASK</option>
            <option value="REFUSE">REFUSE</option>
          </NativeSelect>
          <NativeSelect
            aria-label="Filter by taint state"
            value={taintFilter}
            onChange={(e) => setTaintFilter(e.target.value)}
          >
            <option value="ALL">All Taint States</option>
            <option value="CLEAN">Clean</option>
            <option value="TAINTED">Tainted</option>
          </NativeSelect>
        </div>
      </Card>

      {decisionsQuery.isLoading ? (
        <LoadingTable rows={7} />
      ) : decisionsQuery.isError ? (
        <ErrorState error={decisionsQuery.error} onRetry={() => void decisionsQuery.refetch()} />
      ) : filtered.length === 0 ? (
        <EmptyState
          icon={<Scale className="h-5 w-5" />}
          title="No security decisions found"
          description="Policy evaluation records appear here when agents request guarded actions."
        />
      ) : (
        <Card className="overflow-hidden">
          <TableWrapper>
            <TableHeader>
              <TableRow>
                <TableHead>Decision</TableHead>
                <TableHead>Operation</TableHead>
                <TableHead>Agent</TableHead>
                <TableHead>Session</TableHead>
                <TableHead>Taint</TableHead>
                <TableHead>Blast Radius</TableHead>
                <TableHead>Policy</TableHead>
                <TableHead>Timestamp</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {filtered.map((d) => (
                <TableRow key={d.decision_id} onClick={() => setSelected(d)} className="cursor-pointer">
                  <TableCell>
                    <DecisionBadge action={d.action} />
                  </TableCell>
                  <TableCell>
                    <div className="font-medium text-foreground">{formatEnumLabel(d.operation)}</div>
                    {d.target_resource && (
                      <div className="font-mono text-[11px] text-muted-foreground max-w-[200px] truncate">
                        {d.target_resource}
                      </div>
                    )}
                  </TableCell>
                  <TableCell className="font-mono">{truncateId(d.agent_id, 14)}</TableCell>
                  <TableCell className="font-mono text-muted-foreground">
                    {truncateId(d.session_id, 12)}
                  </TableCell>
                  <TableCell>
                    <TaintBadge state={d.taint_state} />
                  </TableCell>
                  <TableCell>
                    <BlastRadiusBadge radius={d.blast_radius} />
                  </TableCell>
                  <TableCell className="font-mono text-[11px]">{d.policy_id}</TableCell>
                  <TableCell className="whitespace-nowrap text-muted-foreground tabular-nums">
                    {formatDateTime(d.timestamp)}
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </TableWrapper>
          {decisionsQuery.data?.meta && (
            <PaginationBar
              page={decisionsQuery.data.meta.page}
              limit={decisionsQuery.data.meta.limit}
              total={decisionsQuery.data.meta.total}
              onPageChange={setPage}
            />
          )}
        </Card>
      )}

      <Sheet open={Boolean(selected)} onOpenChange={(o) => !o && setSelected(null)}>
        <SheetContent>
          <SheetHeader>
            <SheetTitle>Decision details</SheetTitle>
            <SheetDescription className="font-mono">{selected?.decision_id}</SheetDescription>
          </SheetHeader>
          {selected && (
            <div className="flex-1 overflow-y-auto p-6 space-y-5">
              <div className="flex flex-wrap gap-2">
                <DecisionBadge action={selected.action} />
                <TaintBadge state={selected.taint_state} />
                <BlastRadiusBadge radius={selected.blast_radius} />
                <RiskBadge risk={selected.risk_level} />
                {selected.propagate_taint && <Badge variant="mauve">Propagates taint</Badge>}
              </div>

              <div className="rounded-xl border border-border bg-muted/35 p-4 text-xs leading-relaxed text-foreground">
                <div className="text-[11px] font-semibold uppercase tracking-wider text-muted-foreground mb-1">
                  Policy Explanation
                </div>
                {selected.explanation}
              </div>

              <dl>
                <DetailRow label="Attempted Operation" value={formatEnumLabel(selected.operation)} />
                <DetailRow label="Target Resource" value={selected.target_resource} mono />
                <DetailRow label="Source Resource" value={selected.source_resource} mono />
                <DetailRow label="Agent ID" value={selected.agent_id} mono />
                <DetailRow label="Session ID" value={selected.session_id} mono />
                <DetailRow label="Workspace" value={selected.workspace_id} mono />
                <DetailRow
                  label="Applied Policy"
                  value={`${selected.policy_id} (v${selected.policy_version})`}
                  mono
                />
                <DetailRow
                  label="Source Lineage"
                  value={
                    selected.source_lineage.length > 0
                      ? selected.source_lineage.join(', ')
                      : 'None'
                  }
                  mono
                />
                <DetailRow label="Approval ID" value={selected.approval_id} mono />
                <DetailRow label="Timestamp" value={formatDateTime(selected.timestamp)} />
              </dl>

              <div className="flex flex-wrap gap-2 pt-2">
                <Button variant="outline" size="sm" asChild>
                  <Link to={`/lineage?session_id=${encodeURIComponent(selected.session_id)}`}>
                    <GitBranch className="h-3.5 w-3.5" />
                    Inspect session lineage
                  </Link>
                </Button>
                {selected.approval_id && (
                  <Button variant="secondary" size="sm" asChild>
                    <Link to="/approvals">Open Approval Queue</Link>
                  </Button>
                )}
              </div>
            </div>
          )}
        </SheetContent>
      </Sheet>
    </div>
  );
}
