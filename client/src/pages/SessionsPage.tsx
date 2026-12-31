import { useMemo, useState } from 'react';
import { Link, useSearchParams } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { GitBranch, History, RefreshCw, Search } from 'lucide-react';
import { getSessionEvents, listSessions } from '@/services/sessions.service';
import { listFiles } from '@/services/lineage.service';
import { listDecisions } from '@/services/decisions.service';
import { queryKeys } from '@/hooks/queryKeys';
import type { Session } from '@/types/api';
import { Card } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Input } from '@/components/ui/controls';
import { NativeSelect, Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/interactive';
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
import { DecisionBadge, TaintBadge } from '@/components/StatusBadges';
import { DetailRow, EmptyState, ErrorState, LoadingTable, PageHeader } from '@/components/StateViews';
import { formatDateTime, formatEnumLabel, formatRelativeTime, truncateId } from '@/utils/format';

export function SessionsPage() {
  const [searchParams, setSearchParams] = useSearchParams();
  const selectedId = searchParams.get('selected');

  const [search, setSearch] = useState('');
  const [taintFilter, setTaintFilter] = useState<string>('ALL');
  const [page, setPage] = useState(1);
  const limit = 20;

  const sessionsQuery = useQuery({
    queryKey: queryKeys.sessions(page, limit),
    queryFn: ({ signal }) => listSessions({ page, limit }, signal),
  });

  const filesQuery = useQuery({
    queryKey: queryKeys.files(1, 200),
    queryFn: ({ signal }) => listFiles({ page: 1, limit: 200 }, signal),
    enabled: Boolean(selectedId),
    retry: false,
  });

  const decisionsQuery = useQuery({
    queryKey: queryKeys.decisions(1, 200),
    queryFn: ({ signal }) => listDecisions({ page: 1, limit: 200 }, signal),
    enabled: Boolean(selectedId),
    retry: false,
  });

  const sessionEventsQuery = useQuery({
    queryKey: queryKeys.sessionEvents(selectedId ?? ''),
    queryFn: ({ signal }) => getSessionEvents(selectedId!, { page: 1, limit: 100 }, signal),
    enabled: Boolean(selectedId),
  });

  const filteredSessions = useMemo(() => {
    const q = search.trim().toLowerCase();
    return (sessionsQuery.data?.data ?? []).filter((s) => {
      if (taintFilter !== 'ALL' && s.taint_state !== taintFilter) return false;
      if (!q) return true;
      return (
        s.session_id.toLowerCase().includes(q) ||
        s.agent_id.toLowerCase().includes(q) ||
        s.workspace_id.toLowerCase().includes(q)
      );
    });
  }, [sessionsQuery.data, search, taintFilter]);

  const selectedSession: Session | null = useMemo(() => {
    if (!selectedId) return null;
    return (sessionsQuery.data?.data ?? []).find((s) => s.session_id === selectedId) ?? null;
  }, [sessionsQuery.data, selectedId]);

  const relatedFiles = useMemo(
    () =>
      selectedSession
        ? (filesQuery.data?.data ?? []).filter((f) =>
            f.contributing_session_ids.includes(selectedSession.session_id)
          )
        : [],
    [filesQuery.data, selectedSession]
  );

  const relatedDecisions = useMemo(
    () =>
      selectedSession
        ? (decisionsQuery.data?.data ?? []).filter(
            (d) => d.session_id === selectedSession.session_id
          )
        : [],
    [decisionsQuery.data, selectedSession]
  );

  return (
    <div className="space-y-6">
      <PageHeader
        title="Sessions"
        description="Track coding agent execution sessions, inherited taint sources, and related decisions."
        actions={
          <Button variant="outline" size="sm" onClick={() => void sessionsQuery.refetch()}>
            <RefreshCw className={`h-3.5 w-3.5 ${sessionsQuery.isFetching ? 'animate-spin' : ''}`} />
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
              placeholder="Search session ID, agent, or workspace…"
              className="pl-9"
            />
          </div>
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

      {sessionsQuery.isLoading ? (
        <LoadingTable rows={6} />
      ) : sessionsQuery.isError ? (
        <ErrorState error={sessionsQuery.error} onRetry={() => void sessionsQuery.refetch()} />
      ) : filteredSessions.length === 0 ? (
        <EmptyState
          icon={<History className="h-5 w-5" />}
          title="No sessions recorded"
          description="Sessions appear once an agent begins an instrumented run."
        />
      ) : (
        <Card className="overflow-hidden">
          <TableWrapper>
            <TableHeader>
              <TableRow>
                <TableHead>Session ID</TableHead>
                <TableHead>Agent</TableHead>
                <TableHead>Workspace</TableHead>
                <TableHead>Taint State</TableHead>
                <TableHead>Sources</TableHead>
                <TableHead>Status</TableHead>
                <TableHead>Started</TableHead>
                <TableHead>Last Activity</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {filteredSessions.map((session) => (
                <TableRow
                  key={session.session_id}
                  onClick={() => setSearchParams({ selected: session.session_id })}
                  className="cursor-pointer"
                >
                  <TableCell className="font-mono font-medium text-foreground">
                    {truncateId(session.session_id, 16)}
                  </TableCell>
                  <TableCell className="font-mono">{truncateId(session.agent_id, 16)}</TableCell>
                  <TableCell className="font-mono text-muted-foreground max-w-[180px] truncate">
                    {session.workspace_id}
                  </TableCell>
                  <TableCell>
                    <TaintBadge state={session.taint_state} />
                  </TableCell>
                  <TableCell className="tabular-nums">
                    {session.source_ids.length > 0 ? (
                      <Badge variant="mauve">{session.source_ids.length} linked</Badge>
                    ) : (
                      <span className="text-muted-foreground">None</span>
                    )}
                  </TableCell>
                  <TableCell>
                    <Badge variant={session.status === 'ACTIVE' ? 'success' : 'secondary'}>
                      {formatEnumLabel(session.status)}
                    </Badge>
                  </TableCell>
                  <TableCell className="whitespace-nowrap text-muted-foreground">
                    {formatDateTime(session.started_at)}
                  </TableCell>
                  <TableCell className="whitespace-nowrap text-muted-foreground">
                    {formatRelativeTime(session.updated_at)}
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </TableWrapper>
          {sessionsQuery.data?.meta && (
            <PaginationBar
              page={sessionsQuery.data.meta.page}
              limit={sessionsQuery.data.meta.limit}
              total={sessionsQuery.data.meta.total}
              onPageChange={setPage}
            />
          )}
        </Card>
      )}

      <Sheet
        open={Boolean(selectedSession)}
        onOpenChange={(open) => {
          if (!open) setSearchParams({});
        }}
      >
        <SheetContent>
          <SheetHeader>
            <SheetTitle>Session details</SheetTitle>
            <SheetDescription className="font-mono">{selectedSession?.session_id}</SheetDescription>
          </SheetHeader>
          {selectedSession && (
            <div className="flex-1 overflow-y-auto p-6 space-y-5">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="flex items-center gap-2">
                  <TaintBadge state={selectedSession.taint_state} />
                  <Badge variant="secondary">{formatEnumLabel(selectedSession.status)}</Badge>
                </div>
                <Button variant="outline" size="sm" asChild>
                  <Link to={`/lineage?session_id=${encodeURIComponent(selectedSession.session_id)}`}>
                    <GitBranch className="h-3.5 w-3.5" />
                    Explore lineage
                  </Link>
                </Button>
              </div>

              <dl>
                <DetailRow label="Session ID" value={selectedSession.session_id} mono />
                <DetailRow label="Agent ID" value={selectedSession.agent_id} mono />
                <DetailRow label="Workspace" value={selectedSession.workspace_id} mono />
                <DetailRow label="Started" value={formatDateTime(selectedSession.started_at)} />
                <DetailRow label="Updated" value={formatDateTime(selectedSession.updated_at)} />
                <DetailRow
                  label="Taint sources"
                  value={
                    selectedSession.source_ids.length > 0
                      ? selectedSession.source_ids.join(', ')
                      : 'None'
                  }
                  mono
                />
              </dl>

              <Tabs defaultValue="events">
                <TabsList>
                  <TabsTrigger value="events">
                    Events ({sessionEventsQuery.data?.data.length ?? 0})
                  </TabsTrigger>
                  <TabsTrigger value="files">Files ({relatedFiles.length})</TabsTrigger>
                  <TabsTrigger value="decisions">
                    Decisions ({relatedDecisions.length})
                  </TabsTrigger>
                </TabsList>
                <TabsContent value="events" className="space-y-2">
                  {sessionEventsQuery.isLoading ? (
                    <p className="text-xs text-muted-foreground">Loading session events…</p>
                  ) : (sessionEventsQuery.data?.data ?? []).length === 0 ? (
                    <p className="text-xs text-muted-foreground">No events recorded for this session.</p>
                  ) : (
                    (sessionEventsQuery.data?.data ?? []).map((evt) => (
                      <div key={evt.event_id} className="rounded-lg border border-border p-3 text-xs space-y-1">
                        <div className="flex items-center justify-between gap-2">
                          <Badge variant="secondary">{formatEnumLabel(evt.category)}</Badge>
                          <span className="text-[10px] text-muted-foreground">
                            {formatDateTime(evt.timestamp)}
                          </span>
                        </div>
                        <p className="text-foreground">{evt.summary}</p>
                      </div>
                    ))
                  )}
                </TabsContent>
                <TabsContent value="files" className="space-y-2">
                  {relatedFiles.length === 0 ? (
                    <p className="text-xs text-muted-foreground">No files linked to this session.</p>
                  ) : (
                    relatedFiles.map((file) => (
                      <Link
                        key={file.file_id}
                        to={`/lineage?file_id=${encodeURIComponent(file.file_id)}`}
                        className="flex items-center justify-between rounded-lg border border-border p-3 text-xs hover:bg-accent/40"
                      >
                        <span className="font-mono truncate">{file.relative_path}</span>
                        <TaintBadge state={file.taint_state} />
                      </Link>
                    ))
                  )}
                </TabsContent>
                <TabsContent value="decisions" className="space-y-2">
                  {relatedDecisions.length === 0 ? (
                    <p className="text-xs text-muted-foreground">No decisions evaluated in this session.</p>
                  ) : (
                    relatedDecisions.map((d) => (
                      <div key={d.decision_id} className="rounded-lg border border-border p-3 text-xs space-y-1">
                        <div className="flex items-center justify-between gap-2">
                          <span className="font-medium">{formatEnumLabel(d.operation)}</span>
                          <DecisionBadge action={d.action} />
                        </div>
                        <p className="text-[11px] text-muted-foreground">{d.explanation}</p>
                      </div>
                    ))
                  )}
                </TabsContent>
              </Tabs>
            </div>
          )}
        </SheetContent>
      </Sheet>
    </div>
  );
}
