import { useEffect, useMemo, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { ArrowRight, Bot, FileCode2, History, Search } from 'lucide-react';
import { allNavItems } from '@/config/navigation';
import { listAgents } from '@/services/agents.service';
import { listSessions } from '@/services/sessions.service';
import { listFiles } from '@/services/lineage.service';
import { queryKeys } from '@/hooks/queryKeys';
import { Dialog, DialogContent, DialogHeader, DialogTitle } from '@/components/ui/overlay';
import { Input } from '@/components/ui/controls';
import { Badge } from '@/components/ui/badge';

export function GlobalSearch({
  open,
  onOpenChange,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const navigate = useNavigate();
  const [query, setQuery] = useState('');

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        onOpenChange(!open);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [open, onOpenChange]);

  const agentsQuery = useQuery({
    queryKey: queryKeys.agents(1, 50),
    queryFn: ({ signal }) => listAgents({ page: 1, limit: 50 }, signal),
    enabled: open,
    retry: false,
  });

  const sessionsQuery = useQuery({
    queryKey: queryKeys.sessions(1, 50),
    queryFn: ({ signal }) => listSessions({ page: 1, limit: 50 }, signal),
    enabled: open,
    retry: false,
  });

  const filesQuery = useQuery({
    queryKey: queryKeys.files(1, 50),
    queryFn: ({ signal }) => listFiles({ page: 1, limit: 50 }, signal),
    enabled: open,
    retry: false,
  });

  const q = query.trim().toLowerCase();

  const matchingPages = useMemo(
    () =>
      allNavItems.filter(
        (item) =>
          !q ||
          item.label.toLowerCase().includes(q) ||
          item.description.toLowerCase().includes(q)
      ),
    [q]
  );

  const matchingAgents = useMemo(
    () =>
      (agentsQuery.data?.data ?? [])
        .filter(
          (a) =>
            q &&
            (a.name.toLowerCase().includes(q) ||
              a.agent_id.toLowerCase().includes(q) ||
              a.workspace_id.toLowerCase().includes(q))
        )
        .slice(0, 4),
    [agentsQuery.data, q]
  );

  const matchingSessions = useMemo(
    () =>
      (sessionsQuery.data?.data ?? [])
        .filter(
          (s) =>
            q &&
            (s.session_id.toLowerCase().includes(q) ||
              s.agent_id.toLowerCase().includes(q) ||
              s.workspace_id.toLowerCase().includes(q))
        )
        .slice(0, 4),
    [sessionsQuery.data, q]
  );

  const matchingFiles = useMemo(
    () =>
      (filesQuery.data?.data ?? [])
        .filter(
          (f) =>
            q &&
            (f.relative_path.toLowerCase().includes(q) || f.file_id.toLowerCase().includes(q))
        )
        .slice(0, 4),
    [filesQuery.data, q]
  );

  const go = (path: string) => {
    navigate(path);
    onOpenChange(false);
    setQuery('');
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="p-0 overflow-hidden max-w-xl gap-0">
        <DialogHeader className="sr-only">
          <DialogTitle>Search Agamotto Console</DialogTitle>
        </DialogHeader>
        <div className="flex items-center gap-2.5 border-b border-border px-4 py-3">
          <Search className="h-4 w-4 text-muted-foreground shrink-0" />
          <Input
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search pages, agents, sessions, or tracked files…"
            className="border-0 shadow-none focus-visible:ring-0 px-0 h-8"
            autoFocus
          />
          <kbd className="hidden sm:inline-flex items-center rounded border border-border bg-muted px-1.5 py-0.5 text-[10px] font-medium text-muted-foreground">
            ESC
          </kbd>
        </div>

        <div className="max-h-[380px] overflow-y-auto p-2 space-y-3">
          {matchingPages.length > 0 && (
            <div>
              <div className="px-2 py-1 text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                Navigation
              </div>
              <div className="space-y-0.5">
                {matchingPages.map((item) => {
                  const Icon = item.icon;
                  return (
                    <button
                      key={item.path}
                      onClick={() => go(item.path)}
                      className="flex w-full items-center justify-between rounded-lg px-2.5 py-2 text-left text-xs transition-colors hover:bg-accent"
                    >
                      <div className="flex items-center gap-2.5 min-w-0">
                        <Icon className="h-4 w-4 text-primary shrink-0" />
                        <div className="min-w-0">
                          <div className="font-medium text-foreground">{item.label}</div>
                          <div className="truncate text-[11px] text-muted-foreground">
                            {item.description}
                          </div>
                        </div>
                      </div>
                      <ArrowRight className="h-3.5 w-3.5 text-muted-foreground shrink-0" />
                    </button>
                  );
                })}
              </div>
            </div>
          )}

          {matchingAgents.length > 0 && (
            <div>
              <div className="px-2 py-1 text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                AI Agents
              </div>
              {matchingAgents.map((a) => (
                <button
                  key={a.agent_id}
                  onClick={() => go(`/agents?selected=${encodeURIComponent(a.agent_id)}`)}
                  className="flex w-full items-center justify-between rounded-lg px-2.5 py-2 text-left text-xs hover:bg-accent"
                >
                  <div className="flex items-center gap-2.5 min-w-0">
                    <Bot className="h-4 w-4 text-primary shrink-0" />
                    <span className="font-medium truncate">{a.name}</span>
                    <span className="font-mono text-[11px] text-muted-foreground truncate">
                      {a.agent_id}
                    </span>
                  </div>
                  <Badge variant="outline">{a.status}</Badge>
                </button>
              ))}
            </div>
          )}

          {matchingSessions.length > 0 && (
            <div>
              <div className="px-2 py-1 text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                Sessions
              </div>
              {matchingSessions.map((s) => (
                <button
                  key={s.session_id}
                  onClick={() => go(`/sessions?selected=${encodeURIComponent(s.session_id)}`)}
                  className="flex w-full items-center justify-between rounded-lg px-2.5 py-2 text-left text-xs hover:bg-accent"
                >
                  <div className="flex items-center gap-2.5 min-w-0">
                    <History className="h-4 w-4 text-primary shrink-0" />
                    <span className="font-mono truncate">{s.session_id}</span>
                  </div>
                  <Badge variant={s.taint_state === 'TAINTED' ? 'mauve' : 'success'}>
                    {s.taint_state}
                  </Badge>
                </button>
              ))}
            </div>
          )}

          {matchingFiles.length > 0 && (
            <div>
              <div className="px-2 py-1 text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                Tracked Files
              </div>
              {matchingFiles.map((f) => (
                <button
                  key={f.file_id}
                  onClick={() => go(`/lineage?file_id=${encodeURIComponent(f.file_id)}`)}
                  className="flex w-full items-center justify-between rounded-lg px-2.5 py-2 text-left text-xs hover:bg-accent"
                >
                  <div className="flex items-center gap-2.5 min-w-0">
                    <FileCode2 className="h-4 w-4 text-primary shrink-0" />
                    <span className="font-mono truncate">{f.relative_path}</span>
                  </div>
                  <Badge variant={f.taint_state === 'TAINTED' ? 'mauve' : 'success'}>
                    {f.taint_state}
                  </Badge>
                </button>
              ))}
            </div>
          )}

          {matchingPages.length === 0 &&
            matchingAgents.length === 0 &&
            matchingSessions.length === 0 &&
            matchingFiles.length === 0 && (
              <div className="py-8 text-center text-xs text-muted-foreground">
                No matching pages or live records for &ldquo;{query}&rdquo;.
              </div>
            )}
        </div>
      </DialogContent>
    </Dialog>
  );
}
