import { useMemo, useState } from 'react';
import { Link } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import {
  Area,
  AreaChart,
  Bar,
  BarChart,
  CartesianGrid,
  Cell,
  Pie,
  PieChart,
  ResponsiveContainer,
  Tooltip as RechartsTooltip,
  XAxis,
  YAxis,
} from 'recharts';
import {
  Activity,
  ArrowRight,
  Bot,
  GitBranch,
  History,
  RefreshCw,
  ShieldAlert,
  ShieldBan,
  ShieldCheck,
} from 'lucide-react';
import { getDashboardOverview } from '@/services/dashboard.service';
import { listApprovals } from '@/services/approvals.service';
import { listAuditEvents } from '@/services/audit.service';
import { queryKeys } from '@/hooks/queryKeys';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { NativeSelect } from '@/components/ui/interactive';
import {
  AgentStatusBadge,
  DecisionBadge,
  TaintBadge,
} from '@/components/StatusBadges';
import { EmptyState, ErrorState, LoadingCards, PageHeader } from '@/components/StateViews';
import { formatEnumLabel, formatRelativeTime, truncateId } from '@/utils/format';

type TimeRange = '24h' | '7d' | '30d' | 'all';

const DECISION_COLORS = {
  act: '#229B70',
  ask: '#D99A38',
  refuse: '#D9535D',
};

function MetricCard({
  label,
  value,
  sublabel,
  icon: Icon,
  accentClass,
  to,
}: {
  label: string;
  value: number;
  sublabel: string;
  icon: React.ComponentType<{ className?: string }>;
  accentClass: string;
  to: string;
}) {
  return (
    <Link to={to} className="group block focus:outline-none">
      <Card className="p-5 transition-all hover:border-primary/40 hover:shadow-elevated">
        <div className="flex items-start justify-between gap-3">
          <div className="space-y-2 min-w-0">
            <div className="text-xs font-medium text-muted-foreground">{label}</div>
            <div className="text-2xl font-bold tracking-tight text-foreground tabular-nums">
              {value.toLocaleString()}
            </div>
            <div className="text-[11px] text-muted-foreground truncate">{sublabel}</div>
          </div>
          <div className={`flex h-9 w-9 shrink-0 items-center justify-center rounded-xl ${accentClass}`}>
            <Icon className="h-4 w-4" />
          </div>
        </div>
      </Card>
    </Link>
  );
}

export function DashboardPage() {
  const [timeRange, setTimeRange] = useState<TimeRange>('all');

  const overviewQuery = useQuery({
    queryKey: queryKeys.dashboard,
    queryFn: ({ signal }) => getDashboardOverview(signal),
    refetchInterval: 20000,
  });

  const approvalsQuery = useQuery({
    queryKey: queryKeys.approvals(1, 50),
    queryFn: ({ signal }) => listApprovals({ page: 1, limit: 50 }, signal),
    enabled: overviewQuery.isSuccess,
    retry: false,
  });

  const auditQuery = useQuery({
    queryKey: queryKeys.auditEvents({ page: 1, limit: 100 }),
    queryFn: ({ signal }) => listAuditEvents({ page: 1, limit: 100 }, signal),
    enabled: overviewQuery.isSuccess,
    retry: false,
  });

  const filteredEvents = useMemo(() => {
    const events = auditQuery.data?.data ?? overviewQuery.data?.recent_events ?? [];
    if (timeRange === 'all') return events;
    const ms =
      timeRange === '24h'
        ? 24 * 3600 * 1000
        : timeRange === '7d'
          ? 7 * 24 * 3600 * 1000
          : 30 * 24 * 3600 * 1000;
    const cutoff = Date.now() - ms;
    return events.filter((e) => new Date(e.timestamp).getTime() >= cutoff);
  }, [auditQuery.data, overviewQuery.data, timeRange]);

  const categoryChartData = useMemo(() => {
    const counts = new Map<string, number>();
    filteredEvents.forEach((evt) => {
      const key = evt.category;
      counts.set(key, (counts.get(key) ?? 0) + 1);
    });
    return Array.from(counts.entries())
      .map(([category, count]) => ({
        category: formatEnumLabel(category),
        count,
      }))
      .sort((a, b) => b.count - a.count)
      .slice(0, 7);
  }, [filteredEvents]);

  const taintEvents = useMemo(
    () =>
      filteredEvents
        .filter((e) => e.category === 'TAINT' || e.category === 'SOURCE' || e.category === 'LINEAGE')
        .slice(0, 6),
    [filteredEvents]
  );

  const pendingApprovals = useMemo(
    () => (approvalsQuery.data?.data ?? []).filter((a) => a.status === 'PENDING').slice(0, 5),
    [approvalsQuery.data]
  );

  const handleRefresh = () => {
    void overviewQuery.refetch();
    void approvalsQuery.refetch();
    void auditQuery.refetch();
  };

  if (overviewQuery.isLoading) {
    return (
      <div className="space-y-6">
        <PageHeader
          title="Security Dashboard"
          description="Live posture summary across AI coding agents, taint tracking, and policy enforcement."
        />
        <LoadingCards count={6} />
      </div>
    );
  }

  if (overviewQuery.isError) {
    return (
      <div className="space-y-6">
        <PageHeader
          title="Security Dashboard"
          description="Live posture summary across AI coding agents, taint tracking, and policy enforcement."
        />
        <ErrorState
          error={overviewQuery.error}
          onRetry={handleRefresh}
          title="Unable to load dashboard overview"
        />
      </div>
    );
  }

  const data = overviewQuery.data!;
  const decisionPieData = [
    { name: 'ACT', value: data.decisions.act, color: DECISION_COLORS.act },
    { name: 'ASK', value: data.decisions.ask, color: DECISION_COLORS.ask },
    { name: 'REFUSE', value: data.decisions.refuse, color: DECISION_COLORS.refuse },
  ];
  const totalDecisions = data.decisions.act + data.decisions.ask + data.decisions.refuse;

  const sessionBarData = [
    { name: 'Clean', count: data.sessions.clean, fill: '#229B70' },
    { name: 'Tainted', count: data.sessions.tainted, fill: '#B1676A' },
  ];

  const activeAgents = data.agent_status.filter((a) => a.status === 'ACTIVE');

  return (
    <div className="space-y-6">
      <PageHeader
        title="Security Dashboard"
        description="Real-time verification metrics sourced from the Agamotto security ledger."
        actions={
          <>
            <NativeSelect
              aria-label="Filter recent events time range"
              value={timeRange}
              onChange={(e) => setTimeRange(e.target.value as TimeRange)}
            >
              <option value="all">All recorded time</option>
              <option value="24h">Last 24 hours</option>
              <option value="7d">Last 7 days</option>
              <option value="30d">Last 30 days</option>
            </NativeSelect>
            <Button
              variant="outline"
              size="sm"
              onClick={handleRefresh}
              disabled={overviewQuery.isFetching}
            >
              <RefreshCw
                className={`h-3.5 w-3.5 ${overviewQuery.isFetching ? 'animate-spin' : ''}`}
              />
              Refresh
            </Button>
          </>
        }
      />

      {/* 6 KPI Summary Cards */}
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-6">
        <MetricCard
          label="Total AI Agents"
          value={data.agents.total}
          sublabel={`${data.agents.active} currently active`}
          icon={Bot}
          accentClass="bg-[#655FA6]/12 text-[#655FA6]"
          to="/agents"
        />
        <MetricCard
          label="Active Sessions"
          value={data.sessions.total}
          sublabel={`${data.sessions.clean} clean recorded`}
          icon={History}
          accentClass="bg-[#229B70]/12 text-[#229B70]"
          to="/sessions"
        />
        <MetricCard
          label="Tainted Sessions"
          value={data.sessions.tainted}
          sublabel="Inherited untrusted data"
          icon={ShieldAlert}
          accentClass="bg-[#B1676A]/15 text-[#B1676A]"
          to="/sessions"
        />
        <MetricCard
          label="Blocked Operations"
          value={data.security_events.blocked}
          sublabel={`${data.decisions.refuse} policy refusals`}
          icon={ShieldBan}
          accentClass="bg-[#D9535D]/12 text-[#D9535D]"
          to="/decisions"
        />
        <MetricCard
          label="Pending Approvals"
          value={data.approvals.pending}
          sublabel="Awaiting human review"
          icon={ShieldCheck}
          accentClass="bg-[#D99A38]/15 text-[#B87D1D]"
          to="/approvals"
        />
        <MetricCard
          label="Security Events"
          value={data.security_events.total}
          sublabel="Tamper-evident audit entries"
          icon={Activity}
          accentClass="bg-[#CAB6C2]/30 text-[#655FA6]"
          to="/audit"
        />
      </div>

      {/* Charts Row 1 */}
      <div className="grid gap-4 lg:grid-cols-3">
        <Card className="lg:col-span-2">
          <CardHeader className="flex flex-row items-center justify-between space-y-0">
            <div>
              <CardTitle>Security decisions over time</CardTitle>
              <CardDescription>ACT, ASK, and REFUSE evaluations grouped by time bucket</CardDescription>
            </div>
            <div className="hidden sm:flex items-center gap-3 text-[11px] text-muted-foreground">
              <span className="flex items-center gap-1.5">
                <span className="h-2 w-2 rounded-full bg-[#229B70]" /> ACT
              </span>
              <span className="flex items-center gap-1.5">
                <span className="h-2 w-2 rounded-full bg-[#D99A38]" /> ASK
              </span>
              <span className="flex items-center gap-1.5">
                <span className="h-2 w-2 rounded-full bg-[#D9535D]" /> REFUSE
              </span>
            </div>
          </CardHeader>
          <CardContent>
            {data.decision_timeline.length === 0 ? (
              <div className="flex h-[240px] items-center justify-center text-xs text-muted-foreground">
                No policy decision timeline buckets recorded yet.
              </div>
            ) : (
              <div className="h-[240px] w-full">
                <ResponsiveContainer width="100%" height="100%">
                  <AreaChart
                    data={data.decision_timeline}
                    margin={{ top: 8, right: 12, left: -16, bottom: 0 }}
                  >
                    <defs>
                      <linearGradient id="actGrad" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="5%" stopColor="#229B70" stopOpacity={0.22} />
                        <stop offset="95%" stopColor="#229B70" stopOpacity={0} />
                      </linearGradient>
                      <linearGradient id="askGrad" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="5%" stopColor="#D99A38" stopOpacity={0.22} />
                        <stop offset="95%" stopColor="#D99A38" stopOpacity={0} />
                      </linearGradient>
                      <linearGradient id="refuseGrad" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="5%" stopColor="#D9535D" stopOpacity={0.24} />
                        <stop offset="95%" stopColor="#D9535D" stopOpacity={0} />
                      </linearGradient>
                    </defs>
                    <CartesianGrid strokeDasharray="3 3" stroke="var(--ag-border)" vertical={false} />
                    <XAxis
                      dataKey="bucket"
                      tick={{ fontSize: 11, fill: 'var(--ag-muted)' }}
                      axisLine={false}
                      tickLine={false}
                    />
                    <YAxis
                      allowDecimals={false}
                      tick={{ fontSize: 11, fill: 'var(--ag-muted)' }}
                      axisLine={false}
                      tickLine={false}
                    />
                    <RechartsTooltip
                      contentStyle={{
                        backgroundColor: 'var(--ag-surface)',
                        borderColor: 'var(--ag-border)',
                        borderRadius: '10px',
                        fontSize: '12px',
                      }}
                    />
                    <Area
                      type="monotone"
                      dataKey="act"
                      name="ACT"
                      stroke="#229B70"
                      strokeWidth={2}
                      fill="url(#actGrad)"
                    />
                    <Area
                      type="monotone"
                      dataKey="ask"
                      name="ASK"
                      stroke="#D99A38"
                      strokeWidth={2}
                      fill="url(#askGrad)"
                    />
                    <Area
                      type="monotone"
                      dataKey="refuse"
                      name="REFUSE"
                      stroke="#D9535D"
                      strokeWidth={2}
                      fill="url(#refuseGrad)"
                    />
                  </AreaChart>
                </ResponsiveContainer>
              </div>
            )}
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>ACT / ASK / REFUSE split</CardTitle>
            <CardDescription>Distribution across {totalDecisions} evaluated actions</CardDescription>
          </CardHeader>
          <CardContent>
            {totalDecisions === 0 ? (
              <div className="flex h-[240px] items-center justify-center text-xs text-muted-foreground">
                No decisions evaluated yet.
              </div>
            ) : (
              <div className="flex flex-col items-center">
                <div className="h-[180px] w-full">
                  <ResponsiveContainer width="100%" height="100%">
                    <PieChart>
                      <Pie
                        data={decisionPieData}
                        dataKey="value"
                        nameKey="name"
                        innerRadius={52}
                        outerRadius={76}
                        paddingAngle={3}
                        stroke="none"
                      >
                        {decisionPieData.map((entry) => (
                          <Cell key={entry.name} fill={entry.color} />
                        ))}
                      </Pie>
                      <RechartsTooltip
                        contentStyle={{
                          backgroundColor: 'var(--ag-surface)',
                          borderColor: 'var(--ag-border)',
                          borderRadius: '10px',
                          fontSize: '12px',
                        }}
                      />
                    </PieChart>
                  </ResponsiveContainer>
                </div>
                <div className="grid w-full grid-cols-3 gap-2 pt-2 border-t border-border/70">
                  {decisionPieData.map((item) => (
                    <div key={item.name} className="text-center">
                      <div className="flex items-center justify-center gap-1.5 text-[11px] font-medium text-muted-foreground">
                        <span
                          className="h-2 w-2 rounded-full"
                          style={{ backgroundColor: item.color }}
                        />
                        {item.name}
                      </div>
                      <div className="text-sm font-bold tabular-nums mt-0.5">{item.value}</div>
                    </div>
                  ))}
                </div>
              </div>
            )}
          </CardContent>
        </Card>
      </div>

      {/* Charts Row 2 */}
      <div className="grid gap-4 lg:grid-cols-2">
        <Card>
          <CardHeader>
            <CardTitle>Tainted vs clean sessions</CardTitle>
            <CardDescription>Sticky taint propagation across recorded agent sessions</CardDescription>
          </CardHeader>
          <CardContent>
            {data.sessions.total === 0 ? (
              <div className="flex h-[210px] items-center justify-center text-xs text-muted-foreground">
                No agent sessions recorded yet.
              </div>
            ) : (
              <div className="h-[210px] w-full">
                <ResponsiveContainer width="100%" height="100%">
                  <BarChart
                    data={sessionBarData}
                    margin={{ top: 8, right: 16, left: -16, bottom: 0 }}
                    barSize={54}
                  >
                    <CartesianGrid strokeDasharray="3 3" stroke="var(--ag-border)" vertical={false} />
                    <XAxis
                      dataKey="name"
                      tick={{ fontSize: 12, fill: 'var(--ag-muted)' }}
                      axisLine={false}
                      tickLine={false}
                    />
                    <YAxis
                      allowDecimals={false}
                      tick={{ fontSize: 11, fill: 'var(--ag-muted)' }}
                      axisLine={false}
                      tickLine={false}
                    />
                    <RechartsTooltip
                      contentStyle={{
                        backgroundColor: 'var(--ag-surface)',
                        borderColor: 'var(--ag-border)',
                        borderRadius: '10px',
                        fontSize: '12px',
                      }}
                    />
                    <Bar dataKey="count" name="Sessions" radius={[8, 8, 0, 0]}>
                      {sessionBarData.map((entry) => (
                        <Cell key={entry.name} fill={entry.fill} />
                      ))}
                    </Bar>
                  </BarChart>
                </ResponsiveContainer>
              </div>
            )}
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>Security events by category</CardTitle>
            <CardDescription>
              Audit log breakdown ({timeRange === 'all' ? 'latest 100 events' : `last ${timeRange}`})
            </CardDescription>
          </CardHeader>
          <CardContent>
            {categoryChartData.length === 0 ? (
              <div className="flex h-[210px] items-center justify-center text-xs text-muted-foreground">
                No categorized security events in this window.
              </div>
            ) : (
              <div className="h-[210px] w-full">
                <ResponsiveContainer width="100%" height="100%">
                  <BarChart
                    data={categoryChartData}
                    layout="vertical"
                    margin={{ top: 4, right: 20, left: 10, bottom: 0 }}
                    barSize={18}
                  >
                    <CartesianGrid strokeDasharray="3 3" stroke="var(--ag-border)" horizontal={false} />
                    <XAxis
                      type="number"
                      allowDecimals={false}
                      tick={{ fontSize: 11, fill: 'var(--ag-muted)' }}
                      axisLine={false}
                      tickLine={false}
                    />
                    <YAxis
                      type="category"
                      dataKey="category"
                      width={78}
                      tick={{ fontSize: 11, fill: 'var(--ag-muted)' }}
                      axisLine={false}
                      tickLine={false}
                    />
                    <RechartsTooltip
                      contentStyle={{
                        backgroundColor: 'var(--ag-surface)',
                        borderColor: 'var(--ag-border)',
                        borderRadius: '10px',
                        fontSize: '12px',
                      }}
                    />
                    <Bar dataKey="count" name="Events" fill="#655FA6" radius={[0, 6, 6, 0]} />
                  </BarChart>
                </ResponsiveContainer>
              </div>
            )}
          </CardContent>
        </Card>
      </div>

      {/* Operational Lists */}
      <div className="grid gap-4 lg:grid-cols-3">
        {/* Recent Security Events */}
        <Card className="lg:col-span-2">
          <CardHeader className="flex flex-row items-center justify-between space-y-0">
            <div>
              <CardTitle>Recent security events</CardTitle>
              <CardDescription>Latest audit entries verified against the ledger</CardDescription>
            </div>
            <Button variant="ghost" size="sm" asChild>
              <Link to="/audit">
                View all <ArrowRight className="h-3.5 w-3.5" />
              </Link>
            </Button>
          </CardHeader>
          <CardContent>
            {data.recent_events.length === 0 ? (
              <EmptyState
                className="border-0 shadow-none p-6"
                title="No security events yet"
                description="Events will appear here as AI coding agents trigger hooks and evaluations."
              />
            ) : (
              <div className="divide-y divide-border/70">
                {data.recent_events.slice(0, 7).map((evt) => (
                  <div
                    key={evt.event_id}
                    className="flex flex-col gap-1.5 py-3 sm:flex-row sm:items-center sm:justify-between"
                  >
                    <div className="min-w-0 space-y-0.5">
                      <div className="flex flex-wrap items-center gap-2">
                        <Badge variant="secondary">{formatEnumLabel(evt.category)}</Badge>
                        {evt.decision_action && <DecisionBadge action={evt.decision_action} />}
                        <span className="font-mono text-[11px] text-muted-foreground">
                          #{evt.sequence}
                        </span>
                      </div>
                      <p className="text-xs font-medium text-foreground truncate">{evt.summary}</p>
                    </div>
                    <div className="text-[11px] text-muted-foreground shrink-0">
                      {formatRelativeTime(evt.timestamp)}
                    </div>
                  </div>
                ))}
              </div>
            )}
          </CardContent>
        </Card>

        {/* Agent Security Status + Pending Approvals */}
        <div className="space-y-4">
          <Card>
            <CardHeader className="flex flex-row items-center justify-between space-y-0">
              <div>
                <CardTitle>Agent security status</CardTitle>
                <CardDescription>
                  {activeAgents.length} active of {data.agent_status.length} registered
                </CardDescription>
              </div>
              <Button variant="ghost" size="sm" asChild>
                <Link to="/agents">Agents</Link>
              </Button>
            </CardHeader>
            <CardContent className="space-y-2.5">
              {data.agent_status.length === 0 ? (
                <div className="py-5 text-center text-xs text-muted-foreground">
                  No agents registered on the server.
                </div>
              ) : (
                data.agent_status.slice(0, 5).map((agent) => (
                  <div
                    key={agent.agent_id}
                    className="flex items-center justify-between gap-2 rounded-lg border border-border/70 px-3 py-2"
                  >
                    <div className="min-w-0">
                      <div className="text-xs font-semibold truncate">{agent.name}</div>
                      <div className="text-[11px] text-muted-foreground truncate">
                        {formatEnumLabel(agent.agent_type)} · {formatRelativeTime(agent.last_seen_at)}
                      </div>
                    </div>
                    <AgentStatusBadge status={agent.status} />
                  </div>
                ))
              )}
            </CardContent>
          </Card>

          <Card>
            <CardHeader className="flex flex-row items-center justify-between space-y-0">
              <div>
                <CardTitle>Pending approvals</CardTitle>
                <CardDescription>Human sign-off required</CardDescription>
              </div>
              <Button variant="ghost" size="sm" asChild>
                <Link to="/approvals">Queue</Link>
              </Button>
            </CardHeader>
            <CardContent className="space-y-2.5">
              {pendingApprovals.length === 0 ? (
                <div className="py-5 text-center text-xs text-muted-foreground">
                  Approval queue is clear.
                </div>
              ) : (
                pendingApprovals.map((apr) => (
                  <Link
                    key={apr.approval_id}
                    to="/approvals"
                    className="flex items-center justify-between gap-2 rounded-lg border border-[#D99A38]/25 bg-[#D99A38]/5 px-3 py-2 hover:bg-[#D99A38]/10 transition-colors"
                  >
                    <div className="min-w-0">
                      <div className="text-xs font-semibold truncate">
                        {formatEnumLabel(apr.operation)}
                      </div>
                      <div className="text-[11px] text-muted-foreground font-mono truncate">
                        {truncateId(apr.agent_id, 18)}
                      </div>
                    </div>
                    <TaintBadge state={apr.taint_state} />
                  </Link>
                ))
              )}
            </CardContent>
          </Card>
        </div>
      </div>

      {/* Latest Taint Propagation Activity */}
      <Card>
        <CardHeader className="flex flex-row items-center justify-between space-y-0">
          <div>
            <CardTitle>Latest taint propagation activity</CardTitle>
            <CardDescription>Source ingestions, taint transitions, and lineage links</CardDescription>
          </div>
          <Button variant="outline" size="sm" asChild>
            <Link to="/lineage">
              <GitBranch className="h-3.5 w-3.5" />
              Open Lineage Explorer
            </Link>
          </Button>
        </CardHeader>
        <CardContent>
          {taintEvents.length === 0 ? (
            <div className="py-6 text-center text-xs text-muted-foreground">
              No taint or lineage propagation events recorded in this period.
            </div>
          ) : (
            <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
              {taintEvents.map((evt) => (
                <div
                  key={evt.event_id}
                  className="rounded-xl border border-border/80 bg-muted/25 p-3.5 space-y-1.5"
                >
                  <div className="flex items-center justify-between gap-2">
                    <Badge variant={evt.category === 'TAINT' ? 'mauve' : 'lavender'}>
                      {formatEnumLabel(evt.category)}
                    </Badge>
                    <span className="text-[10px] text-muted-foreground">
                      {formatRelativeTime(evt.timestamp)}
                    </span>
                  </div>
                  <p className="text-xs font-medium text-foreground line-clamp-2">{evt.summary}</p>
                  <div className="font-mono text-[10px] text-muted-foreground truncate">
                    {evt.session_id ? `session: ${truncateId(evt.session_id, 16)}` : evt.event_type}
                  </div>
                </div>
              ))}
            </div>
          )}
        </CardContent>
      </Card>
    </div>
  );
}
