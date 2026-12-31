import { useQuery } from '@tanstack/react-query';
import { Lock, RefreshCw, ShieldAlert, ShieldCheck, ShieldOff } from 'lucide-react';
import { listPolicies } from '@/services/audit.service';
import { queryKeys } from '@/hooks/queryKeys';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import {
  BlastRadiusBadge,
  DecisionBadge,
  RiskBadge,
  TaintBadge,
} from '@/components/StatusBadges';
import { EmptyState, ErrorState, LoadingTable, PageHeader } from '@/components/StateViews';
import { formatDateTime } from '@/utils/format';

const MATRIX_CELLS = [
  {
    taint: 'CLEAN',
    radius: 'LOW',
    outcome: 'ACT',
    subtitle: 'Low-impact operations in a clean context execute immediately.',
    style: 'border-[#229B70]/35 bg-[#229B70]/8',
    icon: ShieldCheck,
    iconColor: 'text-[#229B70]',
  },
  {
    taint: 'CLEAN',
    radius: 'HIGH',
    outcome: 'ASK / POLICY CHECK',
    subtitle: 'High-impact actions require explicit human confirmation.',
    style: 'border-[#D99A38]/40 bg-[#D99A38]/10',
    icon: ShieldAlert,
    iconColor: 'text-[#B87D1D]',
  },
  {
    taint: 'TAINTED',
    radius: 'LOW',
    outcome: 'ACT + PROPAGATE TAINT',
    subtitle: 'Allowed, but taint propagates monotonically to outputs.',
    style: 'border-[#655FA6]/35 bg-[#655FA6]/8',
    icon: ShieldAlert,
    iconColor: 'text-[#655FA6]',
  },
  {
    taint: 'TAINTED',
    radius: 'HIGH',
    outcome: 'REFUSE',
    subtitle: 'High-impact actions driven by untrusted input are blocked.',
    style: 'border-[#D9535D]/40 bg-[#D9535D]/10',
    icon: ShieldOff,
    iconColor: 'text-[#D9535D]',
  },
];

export function PoliciesPage() {
  const policiesQuery = useQuery({
    queryKey: queryKeys.policies,
    queryFn: ({ signal }) => listPolicies({ page: 1, limit: 100 }, signal),
  });

  return (
    <div className="space-y-6">
      <PageHeader
        title="Policy Engine"
        description="Deterministic 2×2 verification matrix and active read-only policy rules."
        actions={
          <>
            <Badge variant="outline" className="gap-1.5 py-1 px-2.5">
              <Lock className="h-3 w-3" />
              Read-only enforcement
            </Badge>
            <Button variant="outline" size="sm" onClick={() => void policiesQuery.refetch()}>
              <RefreshCw className={`h-3.5 w-3.5 ${policiesQuery.isFetching ? 'animate-spin' : ''}`} />
              Refresh
            </Button>
          </>
        }
      />

      {/* Deterministic 2x2 Matrix */}
      <Card>
        <CardHeader>
          <CardTitle>Deterministic 2×2 Security Matrix</CardTitle>
          <CardDescription>
            Every guarded operation is classified strictly by taint state and blast radius
          </CardDescription>
        </CardHeader>
        <CardContent>
          <div className="grid gap-4 md:grid-cols-2">
            {MATRIX_CELLS.map((cell) => {
              const Icon = cell.icon;
              return (
                <div
                  key={`${cell.taint}-${cell.radius}`}
                  className={`rounded-xl border p-5 space-y-2.5 ${cell.style}`}
                >
                  <div className="flex items-center justify-between gap-2">
                    <div className="flex items-center gap-2 text-xs font-semibold">
                      <Badge variant={cell.taint === 'TAINTED' ? 'mauve' : 'success'}>
                        {cell.taint}
                      </Badge>
                      <span className="text-muted-foreground">+</span>
                      <Badge variant={cell.radius === 'HIGH' ? 'danger' : 'outline'}>
                        {cell.radius}
                      </Badge>
                    </div>
                    <Icon className={`h-5 w-5 ${cell.iconColor}`} />
                  </div>
                  <div className="text-base font-bold tracking-tight text-foreground">
                    {cell.outcome}
                  </div>
                  <p className="text-xs text-muted-foreground leading-relaxed">{cell.subtitle}</p>
                </div>
              );
            })}
          </div>
        </CardContent>
      </Card>

      {/* Policy Rules from Backend */}
      <div className="space-y-3">
        <h2 className="text-sm font-semibold text-foreground">Active backend policy rules</h2>
        {policiesQuery.isLoading ? (
          <LoadingTable rows={4} />
        ) : policiesQuery.isError ? (
          <ErrorState error={policiesQuery.error} onRetry={() => void policiesQuery.refetch()} />
        ) : (policiesQuery.data?.data ?? []).length === 0 ? (
          <EmptyState
            title="No policy rules returned"
            description="The server returned an empty policy catalog."
          />
        ) : (
          <div className="grid gap-4 md:grid-cols-2">
            {(policiesQuery.data?.data ?? []).map((rule) => (
              <Card key={rule.policy_id} className="p-5 space-y-3">
                <div className="flex items-start justify-between gap-3">
                  <div>
                    <h3 className="text-sm font-semibold">{rule.name}</h3>
                    <div className="font-mono text-[11px] text-muted-foreground mt-0.5">
                      {rule.policy_id} · v{rule.version}
                    </div>
                  </div>
                  <DecisionBadge action={rule.action} />
                </div>
                <p className="text-xs text-muted-foreground leading-relaxed">{rule.description}</p>
                <div className="flex flex-wrap items-center gap-2 pt-1">
                  <TaintBadge state={rule.taint_state} />
                  <BlastRadiusBadge radius={rule.blast_radius} />
                  <RiskBadge risk={rule.risk_level} />
                  {rule.propagate_taint && <Badge variant="lavender">Propagate Taint</Badge>}
                  {rule.requires_human_approval && <Badge variant="warning">Human Approval</Badge>}
                  <Badge variant={rule.enabled ? 'success' : 'outline'}>
                    {rule.enabled ? 'Enabled' : 'Disabled'}
                  </Badge>
                </div>
                <div className="text-[10.5px] text-muted-foreground">
                  Defined {formatDateTime(rule.created_at)}
                </div>
              </Card>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
