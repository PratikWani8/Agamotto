import { useMemo, useState } from 'react';
import { Link } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { GitBranch, RefreshCw, Search, ShieldAlert } from 'lucide-react';
import { listFiles, listSources } from '@/services/lineage.service';
import { queryKeys } from '@/hooks/queryKeys';
import { Card } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Input } from '@/components/ui/controls';
import { NativeSelect } from '@/components/ui/interactive';
import {
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
  TableWrapper,
} from '@/components/ui/table';
import { TaintBadge } from '@/components/StatusBadges';
import { EmptyState, ErrorState, LoadingTable, PageHeader } from '@/components/StateViews';
import { formatDateTime, formatEnumLabel, truncateId } from '@/utils/format';

export function SourcesPage() {
  const [search, setSearch] = useState('');
  const [typeFilter, setTypeFilter] = useState('ALL');
  const [trustFilter, setTrustFilter] = useState('ALL');

  const sourcesQuery = useQuery({
    queryKey: queryKeys.sources(1, 200),
    queryFn: ({ signal }) => listSources({ page: 1, limit: 200 }, signal),
  });

  const filesQuery = useQuery({
    queryKey: queryKeys.files(1, 200),
    queryFn: ({ signal }) => listFiles({ page: 1, limit: 200 }, signal),
    enabled: sourcesQuery.isSuccess,
    retry: false,
  });

  const filesBySource = useMemo(() => {
    const map = new Map<string, string[]>();
    for (const file of filesQuery.data?.data ?? []) {
      for (const sid of file.source_ids) {
        if (!map.has(sid)) map.set(sid, []);
        map.get(sid)!.push(file.relative_path);
      }
    }
    return map;
  }, [filesQuery.data]);

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    return (sourcesQuery.data?.data ?? []).filter((s) => {
      if (typeFilter !== 'ALL' && s.source_type !== typeFilter) return false;
      if (trustFilter !== 'ALL' && s.trust_classification !== trustFilter) return false;
      if (!q) return true;
      return (
        s.source_identifier.toLowerCase().includes(q) ||
        s.source_id.toLowerCase().includes(q) ||
        s.agent_id.toLowerCase().includes(q)
      );
    });
  }, [sourcesQuery.data, search, typeFilter, trustFilter]);

  return (
    <div className="space-y-6">
      <PageHeader
        title="Threat Sources"
        description="Registered internal and external inputs with deterministic trust classification and affected files."
        actions={
          <Button variant="outline" size="sm" onClick={() => void sourcesQuery.refetch()}>
            <RefreshCw className={`h-3.5 w-3.5 ${sourcesQuery.isFetching ? 'animate-spin' : ''}`} />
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
              placeholder="Search source identifier, URL, issue, or agent…"
              className="pl-9"
            />
          </div>
          <NativeSelect
            aria-label="Filter by source type"
            value={typeFilter}
            onChange={(e) => setTypeFilter(e.target.value)}
          >
            <option value="ALL">All Types</option>
            <option value="GITHUB_ISSUE">GitHub Issue</option>
            <option value="PULL_REQUEST_COMMENT">Pull Request Comment</option>
            <option value="EXTERNAL_WEB">External Web</option>
            <option value="EXTERNAL_API">External API</option>
            <option value="UNKNOWN_EXTERNAL">Unknown External</option>
            <option value="LOCAL_REPOSITORY">Local Repository</option>
            <option value="WORKSPACE_METADATA">Workspace Metadata</option>
          </NativeSelect>
          <NativeSelect
            aria-label="Filter by trust classification"
            value={trustFilter}
            onChange={(e) => setTrustFilter(e.target.value)}
          >
            <option value="ALL">All Trust States</option>
            <option value="TAINTED">Untrusted (Tainted)</option>
            <option value="CLEAN">Trusted (Clean)</option>
          </NativeSelect>
        </div>
      </Card>

      {sourcesQuery.isLoading ? (
        <LoadingTable rows={6} />
      ) : sourcesQuery.isError ? (
        <ErrorState error={sourcesQuery.error} onRetry={() => void sourcesQuery.refetch()} />
      ) : filtered.length === 0 ? (
        <EmptyState
          icon={<ShieldAlert className="h-5 w-5" />}
          title="No sources recorded"
          description="External issues, PR comments, URLs, API responses, and verified workspace inputs appear here when ingested."
        />
      ) : (
        <Card className="overflow-hidden">
          <TableWrapper>
            <TableHeader>
              <TableRow>
                <TableHead>Source Identifier</TableHead>
                <TableHead>Type</TableHead>
                <TableHead>Trust</TableHead>
                <TableHead>Agent / Session</TableHead>
                <TableHead>Associated Files</TableHead>
                <TableHead>Recorded</TableHead>
                <TableHead>Lineage</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {filtered.map((src) => {
                const linkedFiles = filesBySource.get(src.source_id) ?? [];
                return (
                  <TableRow key={src.source_id}>
                    <TableCell>
                      <div className="font-mono font-medium text-foreground max-w-[260px] truncate">
                        {src.source_identifier}
                      </div>
                      <div className="font-mono text-[10.5px] text-muted-foreground">
                        {truncateId(src.source_id, 18)}
                      </div>
                    </TableCell>
                    <TableCell>
                      <Badge variant="secondary">{formatEnumLabel(src.source_type)}</Badge>
                    </TableCell>
                    <TableCell>
                      <TaintBadge state={src.trust_classification} />
                    </TableCell>
                    <TableCell className="font-mono">
                      <div>{truncateId(src.agent_id, 14)}</div>
                      <div className="text-[10.5px] text-muted-foreground">
                        {truncateId(src.session_id, 14)}
                      </div>
                    </TableCell>
                    <TableCell>
                      {linkedFiles.length === 0 ? (
                        <span className="text-muted-foreground">None linked</span>
                      ) : (
                        <div className="flex flex-wrap gap-1 max-w-[220px]">
                          {linkedFiles.slice(0, 3).map((fp) => (
                            <Badge key={fp} variant="outline" className="font-mono text-[10px]">
                              {fp}
                            </Badge>
                          ))}
                          {linkedFiles.length > 3 && (
                            <Badge variant="secondary">+{linkedFiles.length - 3}</Badge>
                          )}
                        </div>
                      )}
                    </TableCell>
                    <TableCell className="whitespace-nowrap text-muted-foreground">
                      {formatDateTime(src.timestamp)}
                    </TableCell>
                    <TableCell>
                      <Button variant="ghost" size="sm" asChild>
                        <Link to={`/lineage?source_id=${encodeURIComponent(src.source_id)}`}>
                          <GitBranch className="h-3.5 w-3.5" />
                          Trace
                        </Link>
                      </Button>
                    </TableCell>
                  </TableRow>
                );
              })}
            </TableBody>
          </TableWrapper>
        </Card>
      )}
    </div>
  );
}
