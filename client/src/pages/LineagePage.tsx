import { useMemo, useState } from 'react';
import { useSearchParams } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import {
  Background,
  BackgroundVariant,
  Controls,
  MiniMap,
  ReactFlow,
  type NodeMouseHandler,
} from '@xyflow/react';
import '@xyflow/react/dist/style.css';
import {
  ArrowRight,
  FilterX,
  GitBranch,
  RefreshCw,
  ShieldAlert,
  X,
} from 'lucide-react';
import { getFileLineage, getLineage, listFiles, listSources } from '@/services/lineage.service';
import { listAgents } from '@/services/agents.service';
import { listSessions } from '@/services/sessions.service';
import { queryKeys } from '@/hooks/queryKeys';
import type { LineageFilter, LineageNode, TaintState } from '@/types/api';
import { Card } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { NativeSelect, Switch } from '@/components/ui/interactive';
import { TaintBadge } from '@/components/StatusBadges';
import { DetailRow, EmptyState, ErrorState, PageHeader } from '@/components/StateViews';
import { LineageNodeCard, type LineageFlowNode } from '@/features/lineage/LineageNodeCard';
import { buildLineageLayout } from '@/features/lineage/layoutGraph';
import { formatDateTime, formatEnumLabel } from '@/utils/format';

const nodeTypes = {
  agamottoNode: LineageNodeCard,
};

export function LineagePage() {
  const [searchParams, setSearchParams] = useSearchParams();
  const [highlightTaint, setHighlightTaint] = useState(false);
  const [selectedNodeId, setSelectedNodeId] = useState<string | null>(null);

  const filter: LineageFilter = useMemo(
    () => ({
      agent_id: searchParams.get('agent_id') || undefined,
      session_id: searchParams.get('session_id') || undefined,
      file_id: searchParams.get('file_id') || undefined,
      source_id: searchParams.get('source_id') || undefined,
      taint_state: (searchParams.get('taint_state') as TaintState) || undefined,
    }),
    [searchParams]
  );

  const updateFilter = (key: keyof LineageFilter, value: string) => {
    const next = new URLSearchParams(searchParams);
    if (!value || value === 'ALL') {
      next.delete(key);
    } else {
      next.set(key, value);
    }
    setSearchParams(next);
    setSelectedNodeId(null);
  };

  const resetFilters = () => {
    setSearchParams({});
    setSelectedNodeId(null);
  };

  const agentsQuery = useQuery({
    queryKey: queryKeys.agents(1, 100),
    queryFn: ({ signal }) => listAgents({ page: 1, limit: 100 }, signal),
    retry: false,
  });

  const sessionsQuery = useQuery({
    queryKey: queryKeys.sessions(1, 100),
    queryFn: ({ signal }) => listSessions({ page: 1, limit: 100 }, signal),
    retry: false,
  });

  const filesQuery = useQuery({
    queryKey: queryKeys.files(1, 100),
    queryFn: ({ signal }) => listFiles({ page: 1, limit: 100 }, signal),
    retry: false,
  });

  const sourcesQuery = useQuery({
    queryKey: queryKeys.sources(1, 100),
    queryFn: ({ signal }) => listSources({ page: 1, limit: 100 }, signal),
    retry: false,
  });

  const hasExclusiveFileFilter =
    Boolean(filter.file_id) &&
    !filter.agent_id &&
    !filter.session_id &&
    !filter.source_id &&
    !filter.taint_state;

  const lineageQuery = useQuery({
    queryKey: hasExclusiveFileFilter
      ? queryKeys.fileLineage(filter.file_id!)
      : queryKeys.lineage(filter as Record<string, string | undefined>),
    queryFn: ({ signal }) =>
      hasExclusiveFileFilter
        ? getFileLineage(filter.file_id!, signal)
        : getLineage(filter, signal),
  });

  const rawGraph = lineageQuery.data;

  const { nodes, edges } = useMemo(() => {
    if (!rawGraph) return { nodes: [], edges: [] };
    return buildLineageLayout(rawGraph, {
      highlightTaint,
      selectedNodeId,
      direction: 'LR',
    });
  }, [rawGraph, highlightTaint, selectedNodeId]);

  const selectedNode: LineageNode | null = useMemo(() => {
    if (!selectedNodeId || !rawGraph) return null;
    return rawGraph.nodes.find((n) => n.id === selectedNodeId) ?? null;
  }, [selectedNodeId, rawGraph]);

  const connectedLinks = useMemo(() => {
    if (!selectedNode || !rawGraph) return { upstream: [], downstream: [] };
    const nodeById = new Map(rawGraph.nodes.map((n) => [n.id, n]));
    const upstream = rawGraph.edges
      .filter((e) => e.target === selectedNode.id)
      .map((e) => ({ edge: e, node: nodeById.get(e.source) }))
      .filter((x) => Boolean(x.node));
    const downstream = rawGraph.edges
      .filter((e) => e.source === selectedNode.id)
      .map((e) => ({ edge: e, node: nodeById.get(e.target) }))
      .filter((x) => Boolean(x.node));
    return { upstream, downstream };
  }, [selectedNode, rawGraph]);

  const onNodeClick: NodeMouseHandler<LineageFlowNode> = (_event, node) => {
    setSelectedNodeId(node.id);
  };

  const taintedCount = (rawGraph?.nodes ?? []).filter((n) => n.taint_state === 'TAINTED').length;
  const hasFilters = Boolean(
    filter.agent_id || filter.session_id || filter.file_id || filter.source_id || filter.taint_state
  );

  return (
    <div className="space-y-4">
      <PageHeader
        title="File Lineage Explorer"
        description="Interactive provenance graph tracing untrusted sources across agents, sessions, files, and decisions."
        actions={
          <>
            <label className="flex items-center gap-2 rounded-lg border border-border bg-card px-3 h-9 text-xs font-medium cursor-pointer">
              <ShieldAlert className="h-3.5 w-3.5 text-[#B1676A]" />
              Highlight taint
              <Switch checked={highlightTaint} onCheckedChange={setHighlightTaint} />
            </label>
            <Button
              variant="outline"
              size="sm"
              onClick={() => void lineageQuery.refetch()}
              disabled={lineageQuery.isFetching}
            >
              <RefreshCw
                className={`h-3.5 w-3.5 ${lineageQuery.isFetching ? 'animate-spin' : ''}`}
              />
              Refresh
            </Button>
          </>
        }
      />

      {/* Filter Bar */}
      <Card className="p-3.5">
        <div className="flex flex-wrap items-center gap-2.5">
          <NativeSelect
            aria-label="Filter lineage by agent"
            value={filter.agent_id ?? 'ALL'}
            onChange={(e) => updateFilter('agent_id', e.target.value)}
            className="min-w-[140px]"
          >
            <option value="ALL">All Agents</option>
            {(agentsQuery.data?.data ?? []).map((a) => (
              <option key={a.agent_id} value={a.agent_id}>
                {a.name}
              </option>
            ))}
          </NativeSelect>

          <NativeSelect
            aria-label="Filter lineage by session"
            value={filter.session_id ?? 'ALL'}
            onChange={(e) => updateFilter('session_id', e.target.value)}
            className="min-w-[150px]"
          >
            <option value="ALL">All Sessions</option>
            {(sessionsQuery.data?.data ?? []).map((s) => (
              <option key={s.session_id} value={s.session_id}>
                {s.session_id.slice(0, 18)}
              </option>
            ))}
          </NativeSelect>

          <NativeSelect
            aria-label="Filter lineage by file"
            value={filter.file_id ?? 'ALL'}
            onChange={(e) => updateFilter('file_id', e.target.value)}
            className="min-w-[150px]"
          >
            <option value="ALL">All Files</option>
            {(filesQuery.data?.data ?? []).map((f) => (
              <option key={f.file_id} value={f.file_id}>
                {f.relative_path}
              </option>
            ))}
          </NativeSelect>

          <NativeSelect
            aria-label="Filter lineage by source"
            value={filter.source_id ?? 'ALL'}
            onChange={(e) => updateFilter('source_id', e.target.value)}
            className="min-w-[150px]"
          >
            <option value="ALL">All Sources</option>
            {(sourcesQuery.data?.data ?? []).map((s) => (
              <option key={s.source_id} value={s.source_id}>
                {s.source_identifier}
              </option>
            ))}
          </NativeSelect>

          <NativeSelect
            aria-label="Filter lineage by taint state"
            value={filter.taint_state ?? 'ALL'}
            onChange={(e) => updateFilter('taint_state', e.target.value)}
          >
            <option value="ALL">All Taint States</option>
            <option value="TAINTED">Tainted Only</option>
            <option value="CLEAN">Clean Only</option>
          </NativeSelect>

          {hasFilters && (
            <Button variant="ghost" size="sm" onClick={resetFilters}>
              <FilterX className="h-3.5 w-3.5" />
              Clear filters
            </Button>
          )}

          <div className="ml-auto flex items-center gap-2 text-[11px] text-muted-foreground tabular-nums">
            <Badge variant="outline">{rawGraph?.nodes.length ?? 0} nodes</Badge>
            <Badge variant="outline">{rawGraph?.edges.length ?? 0} edges</Badge>
            {taintedCount > 0 && <Badge variant="mauve">{taintedCount} tainted</Badge>}
          </div>
        </div>
      </Card>

      {/* Graph Canvas + Node Inspector */}
      {lineageQuery.isLoading ? (
        <Card className="flex h-[540px] items-center justify-center text-xs text-muted-foreground">
          Loading lineage graph from backend…
        </Card>
      ) : lineageQuery.isError ? (
        <ErrorState
          error={lineageQuery.error}
          onRetry={() => void lineageQuery.refetch()}
          title="Unable to load lineage graph"
        />
      ) : nodes.length === 0 ? (
        <EmptyState
          className="h-[460px]"
          icon={<GitBranch className="h-5 w-5" />}
          title="No lineage relationships recorded"
          description="Agamotto only renders verified backend provenance records. No synthetic graph edges are generated."
          action={
            hasFilters ? (
              <Button variant="outline" size="sm" onClick={resetFilters}>
                Clear filters
              </Button>
            ) : undefined
          }
        />
      ) : (
        <div className="grid gap-4 lg:grid-cols-[1fr_340px]">
          <Card className="relative h-[580px] overflow-hidden p-0">
            <ReactFlow
              nodes={nodes}
              edges={edges}
              nodeTypes={nodeTypes}
              onNodeClick={onNodeClick}
              onPaneClick={() => setSelectedNodeId(null)}
              fitView
              fitViewOptions={{ padding: 0.22 }}
              minZoom={0.2}
              maxZoom={1.8}
              proOptions={{ hideAttribution: true }}
            >
              <Background
                variant={BackgroundVariant.Dots}
                gap={20}
                size={1.2}
                color="var(--ag-border)"
              />
              <Controls showInteractive={false} />
              <MiniMap
                nodeColor={(n) =>
                  n.data?.taintState === 'TAINTED' ? '#B1676A' : '#655FA6'
                }
                maskColor="rgba(245, 244, 247, 0.55)"
              />
            </ReactFlow>

            {/* Legend */}
            <div className="absolute left-3 top-3 flex flex-wrap items-center gap-2 rounded-lg border border-border bg-card/92 px-3 py-1.5 text-[10px] font-medium backdrop-blur">
              <span className="flex items-center gap-1.5">
                <span className="h-2 w-2 rounded-full bg-[#B1676A]" />
                Tainted node / edge
              </span>
              <span className="flex items-center gap-1.5">
                <span className="h-2 w-2 rounded-full bg-[#229B70]" />
                Clean node
              </span>
            </div>
          </Card>

          {/* Inspector panel */}
          <Card className="flex h-[580px] flex-col overflow-hidden">
            <div className="flex items-center justify-between border-b border-border px-4 py-3">
              <div>
                <h3 className="text-xs font-semibold">Node Inspector</h3>
                <p className="text-[11px] text-muted-foreground">
                  {selectedNode ? formatEnumLabel(selectedNode.type) : 'Select any graph node'}
                </p>
              </div>
              {selectedNode && (
                <Button
                  variant="ghost"
                  size="icon-sm"
                  onClick={() => setSelectedNodeId(null)}
                  aria-label="Clear selection"
                >
                  <X className="h-3.5 w-3.5" />
                </Button>
              )}
            </div>

            <div className="flex-1 overflow-y-auto p-4 space-y-4">
              {!selectedNode ? (
                <div className="flex h-full flex-col items-center justify-center text-center text-xs text-muted-foreground space-y-2">
                  <GitBranch className="h-6 w-6 text-primary/60" />
                  <p>
                    Click a source, agent, session, file, or decision node to inspect its
                    provenance and inherited taint.
                  </p>
                </div>
              ) : (
                <>
                  <div className="flex flex-wrap items-center gap-2">
                    <Badge variant="lavender">{formatEnumLabel(selectedNode.type)}</Badge>
                    <TaintBadge state={selectedNode.taint_state} />
                  </div>

                  <dl>
                    <DetailRow label="Label" value={selectedNode.label} mono />
                    <DetailRow label="Node ID" value={selectedNode.id} mono />
                    <DetailRow
                      label="Recorded"
                      value={formatDateTime(selectedNode.timestamp)}
                    />
                  </dl>

                  {connectedLinks.upstream.length > 0 && (
                    <div className="space-y-1.5">
                      <div className="text-[11px] font-semibold uppercase tracking-wider text-muted-foreground">
                        Upstream ({connectedLinks.upstream.length})
                      </div>
                      <div className="space-y-1.5">
                        {connectedLinks.upstream.map(({ edge, node }) => (
                          <button
                            key={edge.id}
                            onClick={() => node && setSelectedNodeId(node.id)}
                            className="flex w-full items-center justify-between gap-2 rounded-lg border border-border px-2.5 py-2 text-left text-[11px] hover:bg-accent/50"
                          >
                            <div className="min-w-0">
                              <div className="font-mono font-medium truncate">{node?.label}</div>
                              <div className="text-[10px] text-muted-foreground">
                                {formatEnumLabel(edge.relationship)}
                              </div>
                            </div>
                            <ArrowRight className="h-3 w-3 shrink-0 text-muted-foreground" />
                          </button>
                        ))}
                      </div>
                    </div>
                  )}

                  {connectedLinks.downstream.length > 0 && (
                    <div className="space-y-1.5">
                      <div className="text-[11px] font-semibold uppercase tracking-wider text-muted-foreground">
                        Downstream ({connectedLinks.downstream.length})
                      </div>
                      <div className="space-y-1.5">
                        {connectedLinks.downstream.map(({ edge, node }) => (
                          <button
                            key={edge.id}
                            onClick={() => node && setSelectedNodeId(node.id)}
                            className="flex w-full items-center justify-between gap-2 rounded-lg border border-border px-2.5 py-2 text-left text-[11px] hover:bg-accent/50"
                          >
                            <div className="min-w-0">
                              <div className="font-mono font-medium truncate">{node?.label}</div>
                              <div className="text-[10px] text-muted-foreground">
                                {formatEnumLabel(edge.relationship)}
                              </div>
                            </div>
                            <ArrowRight className="h-3 w-3 shrink-0 text-muted-foreground" />
                          </button>
                        ))}
                      </div>
                    </div>
                  )}

                  <div className="space-y-1.5">
                    <div className="text-[11px] font-semibold uppercase tracking-wider text-muted-foreground">
                      Metadata
                    </div>
                    <pre className="max-h-56 overflow-auto rounded-lg border border-border bg-muted/40 p-2.5 font-mono text-[10.5px]">
                      {JSON.stringify(selectedNode.metadata, null, 2)}
                    </pre>
                  </div>
                </>
              )}
            </div>
          </Card>
        </div>
      )}
    </div>
  );
}
