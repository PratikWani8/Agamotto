import { useMemo, useState } from 'react';
import { Link } from 'react-router-dom';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useForm } from 'react-hook-form';
import { zodResolver } from '@hookform/resolvers/zod';
import { z } from 'zod';
import { toast } from 'sonner';
import {
  CheckCircle2,
  GitBranch,
  RefreshCw,
  ShieldCheck,
  XCircle,
} from 'lucide-react';
import { approveRequest, listApprovals, rejectRequest } from '@/services/approvals.service';
import { listDecisions } from '@/services/decisions.service';
import { useSettings } from '@/hooks/SettingsContext';
import { queryKeys } from '@/hooks/queryKeys';
import type { ApprovalRecord, DecisionRecord } from '@/types/api';
import { Card } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Input, Label, Textarea } from '@/components/ui/controls';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/interactive';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/overlay';
import {
  ApprovalStatusBadge,
  BlastRadiusBadge,
  TaintBadge,
} from '@/components/StatusBadges';
import { EmptyState, ErrorState, LoadingCards, PageHeader } from '@/components/StateViews';
import { formatDateTime, formatEnumLabel, truncateHash, truncateId } from '@/utils/format';

const approvalFormSchema = z.object({
  reviewer: z.string().trim().min(2, 'Reviewer name or email is required'),
  note: z.string().trim().max(400, 'Note must be under 400 characters').optional(),
});

type ApprovalFormValues = z.infer<typeof approvalFormSchema>;

export function ApprovalsPage() {
  const queryClient = useQueryClient();
  const { settings } = useSettings();
  const [statusTab, setStatusTab] = useState<'ALL' | 'PENDING' | 'APPROVED' | 'REJECTED' | 'EXPIRED'>('PENDING');
  const [actionTarget, setActionTarget] = useState<{
    approval: ApprovalRecord;
    mode: 'approve' | 'reject';
  } | null>(null);

  const approvalsQuery = useQuery({
    queryKey: queryKeys.approvals(1, 100),
    queryFn: ({ signal }) => listApprovals({ page: 1, limit: 100 }, signal),
    refetchInterval: 15000,
  });

  const decisionsQuery = useQuery({
    queryKey: queryKeys.decisions(1, 200),
    queryFn: ({ signal }) => listDecisions({ page: 1, limit: 200 }, signal),
    enabled: approvalsQuery.isSuccess,
    retry: false,
  });

  const decisionMap = useMemo(() => {
    const map = new Map<string, DecisionRecord>();
    for (const d of decisionsQuery.data?.data ?? []) {
      map.set(d.decision_id, d);
    }
    return map;
  }, [decisionsQuery.data]);

  const form = useForm<ApprovalFormValues>({
    resolver: zodResolver(approvalFormSchema),
    defaultValues: {
      reviewer: settings.reviewerEmail || settings.displayName || '',
      note: '',
    },
  });

  const openActionModal = (approval: ApprovalRecord, mode: 'approve' | 'reject') => {
    form.reset({
      reviewer: settings.reviewerEmail || settings.displayName || '',
      note: '',
    });
    setActionTarget({ approval, mode });
  };

  // Never mark approved optimistically — strictly await backend confirmation
  const mutation = useMutation({
    mutationFn: async (vars: {
      id: string;
      mode: 'approve' | 'reject';
      reviewer: string;
      note?: string;
    }) => {
      const payload = { reviewer: vars.reviewer, note: vars.note || undefined };
      return vars.mode === 'approve'
        ? approveRequest(vars.id, payload)
        : rejectRequest(vars.id, payload);
    },
    onSuccess: (updated, vars) => {
      toast.success(
        vars.mode === 'approve'
          ? `Approval confirmed (${updated.approval_id})`
          : `Request rejected (${updated.approval_id})`
      );
      setActionTarget(null);
      void queryClient.invalidateQueries({ queryKey: ['approvals'] });
      void queryClient.invalidateQueries({ queryKey: ['decisions'] });
      void queryClient.invalidateQueries({ queryKey: ['audit-events'] });
      void queryClient.invalidateQueries({ queryKey: queryKeys.dashboard });
    },
    onError: (err) => {
      toast.error(err instanceof Error ? err.message : 'Approval action failed');
    },
  });

  const approvals = approvalsQuery.data?.data ?? [];
  const counts = useMemo(
    () => ({
      ALL: approvals.length,
      PENDING: approvals.filter((a) => a.status === 'PENDING').length,
      APPROVED: approvals.filter((a) => a.status === 'APPROVED').length,
      REJECTED: approvals.filter((a) => a.status === 'REJECTED').length,
      EXPIRED: approvals.filter((a) => a.status === 'EXPIRED').length,
    }),
    [approvals]
  );

  const visibleApprovals = useMemo(() => {
    if (statusTab === 'ALL') return approvals;
    return approvals.filter((a) => a.status === statusTab);
  }, [approvals, statusTab]);

  const onSubmit = form.handleSubmit((values) => {
    if (!actionTarget) return;
    mutation.mutate({
      id: actionTarget.approval.approval_id,
      mode: actionTarget.mode,
      reviewer: values.reviewer,
      note: values.note,
    });
  });

  return (
    <div className="space-y-6">
      <PageHeader
        title="Approval Queue"
        description="Human-in-the-loop gate for high-impact actions. State changes only occur after server confirmation."
        actions={
          <Button variant="outline" size="sm" onClick={() => void approvalsQuery.refetch()}>
            <RefreshCw className={`h-3.5 w-3.5 ${approvalsQuery.isFetching ? 'animate-spin' : ''}`} />
            Refresh
          </Button>
        }
      />

      <Tabs value={statusTab} onValueChange={(v) => setStatusTab(v as typeof statusTab)}>
        <TabsList className="flex-wrap h-auto">
          <TabsTrigger value="PENDING">Pending ({counts.PENDING})</TabsTrigger>
          <TabsTrigger value="APPROVED">Approved ({counts.APPROVED})</TabsTrigger>
          <TabsTrigger value="REJECTED">Rejected ({counts.REJECTED})</TabsTrigger>
          <TabsTrigger value="EXPIRED">Expired ({counts.EXPIRED})</TabsTrigger>
          <TabsTrigger value="ALL">All ({counts.ALL})</TabsTrigger>
        </TabsList>
      </Tabs>

      {approvalsQuery.isLoading ? (
        <LoadingCards count={3} />
      ) : approvalsQuery.isError ? (
        <ErrorState error={approvalsQuery.error} onRetry={() => void approvalsQuery.refetch()} />
      ) : visibleApprovals.length === 0 ? (
        <EmptyState
          icon={<ShieldCheck className="h-5 w-5" />}
          title={
            statusTab === 'PENDING'
              ? 'No pending approvals'
              : `No ${statusTab.toLowerCase()} approvals`
          }
          description="Requests requiring human verification appear here when the policy engine returns ASK."
        />
      ) : (
        <div className="space-y-4">
          {visibleApprovals.map((apr) => {
            const linkedDecision = decisionMap.get(apr.decision_id);
            const isPending = apr.status === 'PENDING';

            return (
              <Card key={apr.approval_id} className="p-5 space-y-4">
                <div className="flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
                  <div className="space-y-1.5 min-w-0">
                    <div className="flex flex-wrap items-center gap-2">
                      <ApprovalStatusBadge status={apr.status} />
                      <TaintBadge state={apr.taint_state} />
                      <BlastRadiusBadge radius={apr.blast_radius} />
                      {apr.consumed && <Badge variant="outline">Consumed once</Badge>}
                    </div>
                    <h3 className="text-[15px] font-semibold text-foreground">
                      {formatEnumLabel(apr.operation)}
                      {apr.target_resource && (
                        <span className="ml-2 font-mono text-xs font-normal text-muted-foreground">
                          {apr.target_resource}
                        </span>
                      )}
                    </h3>
                    <p className="text-xs text-muted-foreground leading-relaxed">
                      {linkedDecision?.explanation ??
                        'High-impact operation held for explicit human authorization.'}
                    </p>
                  </div>

                  <div className="flex flex-wrap items-center gap-2 shrink-0">
                    <Button variant="outline" size="sm" asChild>
                      <Link to={`/lineage?session_id=${encodeURIComponent(apr.session_id)}`}>
                        <GitBranch className="h-3.5 w-3.5" />
                        View lineage
                      </Link>
                    </Button>
                    {isPending && (
                      <>
                        <Button
                          variant="success"
                          size="sm"
                          onClick={() => openActionModal(apr, 'approve')}
                        >
                          <CheckCircle2 className="h-3.5 w-3.5" />
                          Approve once
                        </Button>
                        <Button
                          variant="destructive"
                          size="sm"
                          onClick={() => openActionModal(apr, 'reject')}
                        >
                          <XCircle className="h-3.5 w-3.5" />
                          Reject
                        </Button>
                      </>
                    )}
                  </div>
                </div>

                <div className="grid gap-3 rounded-lg border border-border/70 bg-muted/25 p-3.5 text-xs sm:grid-cols-2 lg:grid-cols-4">
                  <div>
                    <div className="text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                      Agent / Session
                    </div>
                    <div className="mt-0.5 font-mono truncate">{truncateId(apr.agent_id, 18)}</div>
                    <div className="font-mono text-[11px] text-muted-foreground truncate">
                      {truncateId(apr.session_id, 18)}
                    </div>
                  </div>
                  <div>
                    <div className="text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                      Policy Rule
                    </div>
                    <div className="mt-0.5 font-mono">{linkedDecision?.policy_id ?? '—'}</div>
                    <div className="text-[11px] text-muted-foreground">
                      v{linkedDecision?.policy_version ?? '—'}
                    </div>
                  </div>
                  <div>
                    <div className="text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                      Origin / Fingerprint
                    </div>
                    <div className="mt-0.5 font-mono truncate">
                      {apr.source_resource ?? linkedDecision?.source_lineage[0] ?? 'None declared'}
                    </div>
                    <div className="font-mono text-[11px] text-muted-foreground">
                      {truncateHash(apr.operation_fingerprint)}
                    </div>
                  </div>
                  <div>
                    <div className="text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                      Requested / Expires
                    </div>
                    <div className="mt-0.5">{formatDateTime(apr.requested_at)}</div>
                    <div className="text-[11px] text-muted-foreground">
                      Expires {formatDateTime(apr.expires_at)}
                    </div>
                  </div>
                </div>

                {apr.reviewer && (
                  <div className="text-[11px] text-muted-foreground">
                    Reviewed by <span className="font-semibold text-foreground">{apr.reviewer}</span>
                    {apr.resolved_at ? ` on ${formatDateTime(apr.resolved_at)}` : ''}
                    {apr.review_note ? ` — "${apr.review_note}"` : ''}
                  </div>
                )}
              </Card>
            );
          })}
        </div>
      )}

      {/* Confirmation Dialog */}
      <Dialog open={Boolean(actionTarget)} onOpenChange={(open) => !open && setActionTarget(null)}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>
              {actionTarget?.mode === 'approve'
                ? 'Confirm one-time approval'
                : 'Reject approval request'}
            </DialogTitle>
            <DialogDescription>
              {actionTarget?.mode === 'approve'
                ? 'Grants single-use approval bound to this exact operation fingerprint. This does not automatically execute the operation.'
                : 'Records an explicit rejection in the tamper-evident audit ledger.'}
            </DialogDescription>
          </DialogHeader>

          {actionTarget && (
            <form onSubmit={onSubmit} className="space-y-4">
              <div className="rounded-lg border border-border bg-muted/35 p-3 text-xs space-y-1">
                <div className="font-semibold">
                  {formatEnumLabel(actionTarget.approval.operation)}
                </div>
                <div className="font-mono text-[11px] text-muted-foreground break-all">
                  {actionTarget.approval.target_resource ?? actionTarget.approval.approval_id}
                </div>
              </div>

              <div className="space-y-1.5">
                <Label htmlFor="reviewer">Reviewer identity</Label>
                <Input
                  id="reviewer"
                  placeholder="operator@example.com"
                  {...form.register('reviewer')}
                />
                {form.formState.errors.reviewer && (
                  <p className="text-[11px] text-[#D9535D]">
                    {form.formState.errors.reviewer.message}
                  </p>
                )}
              </div>

              <div className="space-y-1.5">
                <Label htmlFor="note">Review note (optional)</Label>
                <Textarea
                  id="note"
                  placeholder="Document rationale for this decision…"
                  {...form.register('note')}
                />
                {form.formState.errors.note && (
                  <p className="text-[11px] text-[#D9535D]">
                    {form.formState.errors.note.message}
                  </p>
                )}
              </div>

              <DialogFooter>
                <Button
                  type="button"
                  variant="outline"
                  onClick={() => setActionTarget(null)}
                  disabled={mutation.isPending}
                >
                  Cancel
                </Button>
                <Button
                  type="submit"
                  variant={actionTarget.mode === 'approve' ? 'success' : 'destructive'}
                  disabled={mutation.isPending}
                >
                  {mutation.isPending
                    ? 'Submitting…'
                    : actionTarget.mode === 'approve'
                      ? 'Confirm approve once'
                      : 'Confirm reject'}
                </Button>
              </DialogFooter>
            </form>
          )}
        </DialogContent>
      </Dialog>
    </div>
  );
}
