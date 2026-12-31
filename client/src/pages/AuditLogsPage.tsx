import { useState } from 'react';
import { useMutation, useQuery } from '@tanstack/react-query';
import { toast } from 'sonner';
import {
  CheckCircle2,
  RefreshCw,
  ScrollText,
  ShieldAlert,
  ShieldCheck,
} from 'lucide-react';
import { listAuditEvents, verifyAuditIntegrity } from '@/services/audit.service';
import { queryKeys } from '@/hooks/queryKeys';
import type {
  AuditCategory,
  AuditEvent,
  AuditIntegrityReport,
  DecisionAction,
} from '@/types/api';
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
import { DecisionBadge } from '@/components/StatusBadges';
import { DetailRow, EmptyState, ErrorState, LoadingTable, PageHeader } from '@/components/StateViews';
import { formatDateTime, formatEnumLabel, truncateHash, truncateId } from '@/utils/format';

export function AuditLogsPage() {
  const [page, setPage] = useState(1);
  const [agentId, setAgentId] = useState('');
  const [category, setCategory] = useState('ALL');
  const [decision, setDecision] = useState('ALL');
  const [dateFrom, setDateFrom] = useState('');
  const [dateTo, setDateTo] = useState('');
  const [selected, setSelected] = useState<AuditEvent | null>(null);
  const [integrityReport, setIntegrityReport] = useState<AuditIntegrityReport | null>(null);
  const limit = 20;

  const queryParams = {
    page,
    limit,
    agent_id: agentId.trim() || undefined,
    category: category !== 'ALL' ? (category as AuditCategory) : undefined,
    decision: decision !== 'ALL' ? (decision as DecisionAction) : undefined,
    from: dateFrom ? new Date(`${dateFrom}T00:00:00Z`).toISOString() : undefined,
    to: dateTo ? new Date(`${dateTo}T23:59:59Z`).toISOString() : undefined,
  };

  const auditQuery = useQuery({
    queryKey: queryKeys.auditEvents(queryParams),
    queryFn: ({ signal }) => listAuditEvents(queryParams, signal),
  });

  const verifyMutation = useMutation({
    mutationFn: () => verifyAuditIntegrity(),
    onSuccess: (report) => {
      setIntegrityReport(report);
      if (report.valid) {
        toast.success(`Hash chain verified (${report.total_events} events)`);
      } else {
        toast.error(`Integrity break detected at sequence #${report.broken_at_sequence ?? '?'}`);
      }
    },
    onError: (err) => {
      toast.error(err instanceof Error ? err.message : 'Integrity verification failed');
    },
  });

  return (
    <div className="space-y-6">
      <PageHeader
        title="Audit Logs"
        description="Append-only security history with on-demand SHA-256 hash-chain tamper-evidence verification."
        actions={
          <>
            <Button
              variant="default"
              size="sm"
              onClick={() => verifyMutation.mutate()}
              disabled={verifyMutation.isPending}
            >
              <ShieldCheck className="h-3.5 w-3.5" />
              {verifyMutation.isPending ? 'Verifying…' : 'Verify hash chain'}
            </Button>
            <Button variant="outline" size="sm" onClick={() => void auditQuery.refetch()}>
              <RefreshCw className={`h-3.5 w-3.5 ${auditQuery.isFetching ? 'animate-spin' : ''}`} />
              Refresh
            </Button>
          </>
        }
      />

      {integrityReport && (
        <Card
          className={`p-4 flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between border ${
            integrityReport.valid
              ? 'border-[#229B70]/35 bg-[#229B70]/6'
              : 'border-[#D9535D]/40 bg-[#D9535D]/8'
          }`}
        >
          <div className="flex items-start gap-3">
            {integrityReport.valid ? (
              <CheckCircle2 className="h-5 w-5 text-[#229B70] shrink-0 mt-0.5" />
            ) : (
              <ShieldAlert className="h-5 w-5 text-[#D9535D] shrink-0 mt-0.5" />
            )}
            <div className="space-y-0.5">
              <div className="text-xs font-semibold text-foreground">
                {integrityReport.valid
                  ? 'Tamper-evident hash chain valid'
                  : `Hash chain mismatch at sequence #${integrityReport.broken_at_sequence ?? 'unknown'}`}
              </div>
              <p className="text-[11px] text-muted-foreground">
                {integrityReport.tamper_evident_note}
                {integrityReport.error ? ` (${integrityReport.error})` : ''}
              </p>
            </div>
          </div>
          <div className="text-[11px] font-mono text-muted-foreground shrink-0 text-right">
            <div>{integrityReport.total_events} events · head: {truncateHash(integrityReport.head_hash)}</div>
            <div>Verified {formatDateTime(integrityReport.verified_at)}</div>
          </div>
        </Card>
      )}

      {/* Filter Bar */}
      <Card className="p-4">
        <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-5">
          <Input
            value={agentId}
            onChange={(e) => {
              setAgentId(e.target.value);
              setPage(1);
            }}
            placeholder="Agent ID…"
            aria-label="Filter by agent ID"
          />
          <NativeSelect
            aria-label="Filter by category"
            value={category}
            onChange={(e) => {
              setCategory(e.target.value);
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
            <option value="INTEGRATION">Integration</option>
            <option value="SYSTEM">System</option>
          </NativeSelect>
          <NativeSelect
            aria-label="Filter by decision"
            value={decision}
            onChange={(e) => {
              setDecision(e.target.value);
              setPage(1);
            }}
          >
            <option value="ALL">All Decisions</option>
            <option value="ACT">ACT</option>
            <option value="ASK">ASK</option>
            <option value="REFUSE">REFUSE</option>
          </NativeSelect>
          <Input
            type="date"
            aria-label="From date"
            value={dateFrom}
            onChange={(e) => {
              setDateFrom(e.target.value);
              setPage(1);
            }}
          />
          <Input
            type="date"
            aria-label="To date"
            value={dateTo}
            onChange={(e) => {
              setDateTo(e.target.value);
              setPage(1);
            }}
          />
        </div>
      </Card>

      {auditQuery.isLoading ? (
        <LoadingTable rows={8} />
      ) : auditQuery.isError ? (
        <ErrorState error={auditQuery.error} onRetry={() => void auditQuery.refetch()} />
      ) : (auditQuery.data?.data ?? []).length === 0 ? (
        <EmptyState
          icon={<ScrollText className="h-5 w-5" />}
          title="No audit events found"
          description="No ledger records matched your selected filters."
        />
      ) : (
        <Card className="overflow-hidden">
          <TableWrapper>
            <TableHeader>
              <TableRow>
                <TableHead>Seq / Event ID</TableHead>
                <TableHead>Timestamp</TableHead>
                <TableHead>Agent</TableHead>
                <TableHead>Action / Summary</TableHead>
                <TableHead>Decision</TableHead>
                <TableHead>Policy</TableHead>
                <TableHead>Hash</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {(auditQuery.data?.data ?? []).map((evt) => (
                <TableRow key={evt.event_id} onClick={() => setSelected(evt)} className="cursor-pointer">
                  <TableCell className="font-mono whitespace-nowrap">
                    <div className="font-semibold text-foreground">#{evt.sequence}</div>
                    <div className="text-[10.5px] text-muted-foreground">
                      {truncateId(evt.event_id, 14)}
                    </div>
                  </TableCell>
                  <TableCell className="whitespace-nowrap text-muted-foreground tabular-nums">
                    {formatDateTime(evt.timestamp)}
                  </TableCell>
                  <TableCell className="font-mono">{truncateId(evt.agent_id, 14)}</TableCell>
                  <TableCell>
                    <div className="flex items-center gap-1.5 mb-0.5">
                      <Badge variant="secondary">{formatEnumLabel(evt.category)}</Badge>
                      {evt.operation && (
                        <span className="text-[11px] font-medium text-foreground">
                          {formatEnumLabel(evt.operation)}
                        </span>
                      )}
                    </div>
                    <div className="text-[11px] text-muted-foreground max-w-[280px] truncate">
                      {evt.summary}
                    </div>
                  </TableCell>
                  <TableCell>
                    {evt.decision_action ? <DecisionBadge action={evt.decision_action} /> : '—'}
                  </TableCell>
                  <TableCell className="font-mono text-[11px]">v{evt.policy_version}</TableCell>
                  <TableCell className="font-mono text-[11px] text-muted-foreground">
                    {truncateHash(evt.current_hash, 6, 4)}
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

      <Sheet open={Boolean(selected)} onOpenChange={(o) => !o && setSelected(null)}>
        <SheetContent>
          <SheetHeader>
            <SheetTitle>Audit event #{selected?.sequence}</SheetTitle>
            <SheetDescription className="font-mono">{selected?.event_id}</SheetDescription>
          </SheetHeader>
          {selected && (
            <div className="flex-1 overflow-y-auto p-6 space-y-5">
              <div className="flex flex-wrap gap-2">
                <Badge variant="lavender">{formatEnumLabel(selected.category)}</Badge>
                {selected.decision_action && <DecisionBadge action={selected.decision_action} />}
              </div>
              <dl>
                <DetailRow label="Event Type" value={selected.event_type} mono />
                <DetailRow label="Timestamp" value={formatDateTime(selected.timestamp)} />
                <DetailRow label="Summary" value={selected.summary} />
                <DetailRow label="Agent ID" value={selected.agent_id} mono />
                <DetailRow label="Session ID" value={selected.session_id} mono />
                <DetailRow label="Workspace" value={selected.workspace_id} mono />
                <DetailRow label="Policy Version" value={`v${selected.policy_version}`} mono />
                <DetailRow
                  label="Source Lineage"
                  value={
                    selected.source_lineage.length > 0
                      ? selected.source_lineage.join(', ')
                      : 'None'
                  }
                  mono
                />
                <DetailRow label="Previous Hash" value={selected.previous_hash} mono />
                <DetailRow label="Current Hash" value={selected.current_hash} mono />
              </dl>
              <div className="space-y-1.5">
                <div className="text-xs font-semibold">Metadata</div>
                <pre className="max-h-60 overflow-auto rounded-lg border border-border bg-muted/40 p-3 font-mono text-[10.5px]">
                  {JSON.stringify(selected.metadata, null, 2)}
                </pre>
              </div>
            </div>
          )}
        </SheetContent>
      </Sheet>
    </div>
  );
}
