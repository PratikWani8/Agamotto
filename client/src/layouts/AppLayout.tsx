import { useState } from 'react';
import { Link, NavLink, Outlet, useLocation } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import {
  Bell,
  ChevronRight,
  Lock,
  LogOut,
  Menu,
  Moon,
  PanelLeftClose,
  PanelLeftOpen,
  RefreshCw,
  Search,
  Settings,
  ShieldCheck,
  ShieldOff,
  Sun,
  Wifi,
  WifiOff,
} from 'lucide-react';
import { findNavItem, navGroups } from '@/config/navigation';
import { useRealtime } from '@/hooks/RealtimeContext';
import { useSettings } from '@/hooks/SettingsContext';
import { useAuth } from '@/auth/AuthContext';
import { listApprovals } from '@/services/approvals.service';
import { queryKeys } from '@/hooks/queryKeys';
import { AgamottoLogo } from '@/components/AgamottoLogo';
import { GlobalSearch } from '@/components/GlobalSearch';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Sheet, SheetContent, SheetHeader, SheetTitle } from '@/components/ui/overlay';
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/interactive';
import { formatRelativeTime } from '@/utils/format';
import { cn } from '@/lib/utils';

function SidebarContent({
  collapsed,
  pendingCount,
  onNavigate,
}: {
  collapsed: boolean;
  pendingCount: number;
  onNavigate?: () => void;
}) {
  const { settings } = useSettings();
  const { user } = useAuth();
  const displayName = user?.display_name ?? settings.displayName;
  const email = user?.email ?? settings.reviewerEmail;
  const initials = displayName
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((p) => p[0]?.toUpperCase() ?? '')
    .join('');

  return (
    <div className="flex h-full flex-col">
      <div
        className={cn(
          'flex h-16 shrink-0 items-center border-b border-border px-4',
          collapsed && 'justify-center px-2'
        )}
      >
        <Link to="/" onClick={onNavigate} className="focus:outline-none">
          <AgamottoLogo collapsed={collapsed} />
        </Link>
      </div>

      <nav
        aria-label="Primary navigation"
        className="flex-1 overflow-y-auto px-3 py-4 space-y-5"
      >
        {navGroups.map((group) => (
          <div key={group.title} className="space-y-1">
            {!collapsed && (
              <div className="px-2.5 pb-1 text-[10px] font-semibold tracking-[0.08em] text-muted-foreground/80">
                {group.title}
              </div>
            )}
            {group.items.map((item) => {
              const Icon = item.icon;
              const isApprovals = item.path === '/approvals';
              const linkNode = (
                <NavLink
                  key={item.path}
                  to={item.path}
                  end={item.path === '/dashboard'}
                  onClick={onNavigate}
                  className={({ isActive }) =>
                    cn(
                      'group relative flex items-center gap-2.5 rounded-lg px-2.5 py-2 text-[13px] font-medium transition-all',
                      collapsed && 'justify-center px-0',
                      isActive
                        ? 'bg-accent text-primary shadow-[inset_0_0_0_1px_rgba(101,95,166,0.12)]'
                        : 'text-muted-foreground hover:bg-muted/70 hover:text-foreground'
                    )
                  }
                >
                  {({ isActive }) => (
                    <>
                      {isActive && !collapsed && (
                        <span
                          aria-hidden="true"
                          className="absolute left-0 top-1.5 bottom-1.5 w-[3px] rounded-r-full bg-primary"
                        />
                      )}
                      <Icon
                        className={cn(
                          'h-4 w-4 shrink-0',
                          isActive ? 'text-primary' : 'text-muted-foreground group-hover:text-foreground'
                        )}
                      />
                      {!collapsed && (
                        <span className="truncate flex-1">{item.label}</span>
                      )}
                      {!collapsed && isApprovals && pendingCount > 0 && (
                        <span className="inline-flex h-5 min-w-5 items-center justify-center rounded-full bg-[#D99A38]/15 px-1.5 text-[10px] font-bold text-[#9E6B15] dark:text-[#F0BA63] tabular-nums">
                          {pendingCount}
                        </span>
                      )}
                      {collapsed && isApprovals && pendingCount > 0 && (
                        <span className="absolute right-1.5 top-1.5 h-2 w-2 rounded-full bg-[#D99A38]" />
                      )}
                    </>
                  )}
                </NavLink>
              );

              if (collapsed) {
                return (
                  <Tooltip key={item.path} delayDuration={100}>
                    <TooltipTrigger asChild>{linkNode}</TooltipTrigger>
                    <TooltipContent side="right">
                      {item.label}
                      {isApprovals && pendingCount > 0 ? ` (${pendingCount} pending)` : ''}
                    </TooltipContent>
                  </Tooltip>
                );
              }
              return linkNode;
            })}
          </div>
        ))}
      </nav>

      {/* Bottom user profile section */}
      <div className="shrink-0 border-t border-border p-3">
        <Link
          to="/settings"
          onClick={onNavigate}
          className={cn(
            'flex items-center gap-2.5 rounded-lg p-2 transition-colors hover:bg-muted/70',
            collapsed && 'justify-center px-0'
          )}
        >
          <div className="flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-[#655FA6]/15 text-xs font-bold text-[#655FA6] dark:text-[#B4AEE8]">
            {initials || 'SO'}
          </div>
          {!collapsed && (
            <div className="min-w-0 flex-1 leading-tight">
              <div className="truncate text-xs font-semibold text-foreground">
                {displayName}
              </div>
              <div className="truncate text-[11px] text-muted-foreground">
                {email}
              </div>
            </div>
          )}
        </Link>
      </div>
    </div>
  );
}

export function AppLayout() {
  const location = useLocation();
  const [collapsed, setCollapsed] = useState(false);
  const [mobileOpen, setMobileOpen] = useState(false);
  const [searchOpen, setSearchOpen] = useState(false);

  const {
    health,
    healthLoading,
    backendConnected,
    securityEngineStatus,
    refetchHealth,
    wsStatus,
    notifications,
    unreadCount,
    markAllRead,
  } = useRealtime();
  const { settings, setTheme } = useSettings();
  const { user, logout, authenticated } = useAuth();

  const approvalsQuery = useQuery({
    queryKey: queryKeys.approvals(1, 100),
    queryFn: ({ signal }) => listApprovals({ page: 1, limit: 100 }, signal),
    enabled: backendConnected,
    refetchInterval: 20000,
    retry: false,
  });

  const pendingApprovals = (approvalsQuery.data?.data ?? []).filter(
    (a) => a.status === 'PENDING'
  ).length;

  const activeNav = findNavItem(location.pathname);

  const isDark =
    settings.theme === 'dark' ||
    (settings.theme === 'system' &&
      typeof window !== 'undefined' &&
      window.matchMedia('(prefers-color-scheme: dark)').matches);

  return (
    <div className="flex h-screen w-full overflow-hidden bg-background">
      {/* Desktop persistent sidebar */}
      <aside
        className={cn(
          'hidden lg:flex shrink-0 flex-col border-r border-border bg-[var(--ag-sidebar)] transition-[width] duration-200',
          collapsed ? 'w-[70px]' : 'w-[248px]'
        )}
      >
        <SidebarContent collapsed={collapsed} pendingCount={pendingApprovals} />
      </aside>

      {/* Mobile drawer */}
      <Sheet open={mobileOpen} onOpenChange={setMobileOpen}>
        <SheetContent side="left" className="p-0 bg-[var(--ag-sidebar)]">
          <SheetHeader className="sr-only">
            <SheetTitle>Navigation Menu</SheetTitle>
          </SheetHeader>
          <SidebarContent
            collapsed={false}
            pendingCount={pendingApprovals}
            onNavigate={() => setMobileOpen(false)}
          />
        </SheetContent>
      </Sheet>

      {/* Main area */}
      <div className="flex flex-1 flex-col min-w-0 overflow-hidden">
        {/* Top navigation header */}
        <header className="flex h-16 shrink-0 items-center justify-between gap-3 border-b border-border bg-card/90 backdrop-blur px-4 lg:px-6">
          <div className="flex items-center gap-2 min-w-0">
            <Button
              variant="ghost"
              size="icon-sm"
              className="lg:hidden"
              onClick={() => setMobileOpen(true)}
              aria-label="Open navigation menu"
            >
              <Menu className="h-4 w-4" />
            </Button>

            <Button
              variant="ghost"
              size="icon-sm"
              className="hidden lg:inline-flex text-muted-foreground"
              onClick={() => setCollapsed((c) => !c)}
              aria-label={collapsed ? 'Expand sidebar' : 'Collapse sidebar'}
            >
              {collapsed ? (
                <PanelLeftOpen className="h-4 w-4" />
              ) : (
                <PanelLeftClose className="h-4 w-4" />
              )}
            </Button>

            {/* Breadcrumbs */}
            <nav aria-label="Breadcrumb" className="flex items-center gap-1.5 text-xs min-w-0">
              <Link
                to="/dashboard"
                className="hidden sm:inline text-muted-foreground hover:text-foreground transition-colors"
              >
                Console
              </Link>
              <ChevronRight className="hidden sm:inline h-3.5 w-3.5 text-muted-foreground/60 shrink-0" />
              <span className="font-semibold text-foreground truncate">{activeNav.label}</span>
            </nav>
          </div>

          <div className="flex items-center gap-2 shrink-0">
            {/* Global Search Trigger */}
            <Button
              variant="outline"
              size="sm"
              onClick={() => setSearchOpen(true)}
              className="h-8 gap-2 px-2.5 text-xs font-normal text-muted-foreground bg-muted/40 border-border hover:bg-accent"
              aria-label="Open global search"
            >
              <Search className="h-3.5 w-3.5" />
              <span className="hidden md:inline">Search console…</span>
              <kbd className="hidden md:inline-flex rounded border border-border bg-card px-1 text-[10px] font-medium">
                Ctrl K
              </kbd>
            </Button>

            {/* Backend Connection Status — strictly verified from /health */}
            <Tooltip delayDuration={150}>
              <TooltipTrigger asChild>
                <button
                  onClick={refetchHealth}
                  className={cn(
                    'hidden sm:inline-flex items-center gap-1.5 rounded-full border px-2.5 py-1 text-[11px] font-semibold transition-colors',
                    healthLoading
                      ? 'border-border bg-muted/60 text-muted-foreground'
                      : backendConnected
                        ? 'border-[#229B70]/25 bg-[#229B70]/10 text-[#197856] dark:text-[#4ED2A3]'
                        : 'border-[#D9535D]/25 bg-[#D9535D]/10 text-[#B4333D] dark:text-[#F17E87]'
                  )}
                >
                  {backendConnected ? (
                    <Wifi className="h-3 w-3" />
                  ) : (
                    <WifiOff className="h-3 w-3" />
                  )}
                  <span className="hidden xl:inline">
                    {healthLoading
                      ? 'Checking…'
                      : backendConnected
                        ? health?.status === 'degraded'
                          ? 'API Degraded'
                          : 'API Connected'
                        : 'API Offline'}
                  </span>
                </button>
              </TooltipTrigger>
              <TooltipContent>
                <div className="space-y-1 text-[11px]">
                  <div className="font-semibold">
                    Backend: {backendConnected ? `Connected (${health?.status})` : 'Unreachable'}
                  </div>
                  <div>Database: {health?.database ?? 'Unknown'}</div>
                  <div>WebSocket: {wsStatus}</div>
                  <div className="text-muted-foreground flex items-center gap-1 pt-0.5">
                    <RefreshCw className="h-2.5 w-2.5" /> Click to re-verify /health
                  </div>
                </div>
              </TooltipContent>
            </Tooltip>

            {/* Security Engine Status */}
            <Tooltip delayDuration={150}>
              <TooltipTrigger asChild>
                <div
                  className={cn(
                    'hidden md:inline-flex items-center gap-1.5 rounded-full border px-2.5 py-1 text-[11px] font-semibold',
                    securityEngineStatus === 'running'
                      ? 'border-[#655FA6]/25 bg-[#655FA6]/10 text-[#524C91] dark:text-[#B4AEE8]'
                      : 'border-border bg-muted/60 text-muted-foreground'
                  )}
                >
                  {securityEngineStatus === 'running' ? (
                    <ShieldCheck className="h-3 w-3" />
                  ) : (
                    <ShieldOff className="h-3 w-3" />
                  )}
                  <span className="hidden xl:inline">
                    {securityEngineStatus === 'running'
                      ? 'Engine Active'
                      : securityEngineStatus === 'unavailable'
                        ? 'Engine Down'
                        : 'Engine Unknown'}
                  </span>
                </div>
              </TooltipTrigger>
              <TooltipContent>
                Security engine state reported directly by <code>GET /health</code>.
              </TooltipContent>
            </Tooltip>

            {/* Theme toggle */}
            <Button
              variant="ghost"
              size="icon-sm"
              onClick={() => setTheme(isDark ? 'light' : 'dark')}
              aria-label={isDark ? 'Switch to light theme' : 'Switch to dark theme'}
            >
              {isDark ? <Sun className="h-4 w-4" /> : <Moon className="h-4 w-4" />}
            </Button>

            {/* Notification center */}
            <Popover>
              <PopoverTrigger asChild>
                <Button
                  variant="ghost"
                  size="icon-sm"
                  className="relative"
                  aria-label="Open notifications"
                >
                  <Bell className="h-4 w-4" />
                  {(unreadCount > 0 || pendingApprovals > 0) && (
                    <span className="absolute right-1.5 top-1.5 h-2 w-2 rounded-full bg-[#D9535D]" />
                  )}
                </Button>
              </PopoverTrigger>
              <PopoverContent className="w-80 p-0 overflow-hidden">
                <div className="flex items-center justify-between border-b border-border px-4 py-3">
                  <div>
                    <div className="text-xs font-semibold">Security Notifications</div>
                    <div className="text-[11px] text-muted-foreground">
                      WebSocket: {wsStatus}
                    </div>
                  </div>
                  {unreadCount > 0 && (
                    <Button variant="ghost" size="sm" onClick={markAllRead} className="h-7 text-[11px]">
                      Mark read
                    </Button>
                  )}
                </div>
                <div className="max-h-72 overflow-y-auto divide-y divide-border/70">
                  {pendingApprovals > 0 && (
                    <Link
                      to="/approvals"
                      className="flex items-start justify-between gap-2 bg-[#D99A38]/8 px-4 py-3 text-xs hover:bg-[#D99A38]/12"
                    >
                      <div>
                        <div className="font-semibold text-foreground">
                          {pendingApprovals} pending approval{pendingApprovals > 1 ? 's' : ''}
                        </div>
                        <div className="text-[11px] text-muted-foreground">
                          Requires human decision before action
                        </div>
                      </div>
                      <Badge variant="warning">Action</Badge>
                    </Link>
                  )}
                  {notifications.length === 0 ? (
                    <div className="px-4 py-8 text-center text-xs text-muted-foreground">
                      No real-time alerts received in this session.
                    </div>
                  ) : (
                    notifications.slice(0, 12).map((n) => (
                      <div
                        key={n.id}
                        className={cn(
                          'px-4 py-2.5 text-xs',
                          !n.read && 'bg-accent/35'
                        )}
                      >
                        <div className="flex items-center justify-between gap-2">
                          <span className="font-medium text-foreground">{n.title}</span>
                          <span className="text-[10px] text-muted-foreground shrink-0">
                            {formatRelativeTime(n.timestamp)}
                          </span>
                        </div>
                        <p className="mt-0.5 text-[11px] text-muted-foreground">
                          {n.description}
                        </p>
                      </div>
                    ))
                  )}
                </div>
              </PopoverContent>
            </Popover>

            {/* User menu */}
            <Popover>
              <PopoverTrigger asChild>
                <button
                  aria-label="User menu"
                  className="flex h-8 w-8 items-center justify-center rounded-full bg-[#655FA6] text-xs font-semibold text-white shadow-sm hover:opacity-90 transition-opacity"
                >
                  {(user?.display_name ?? settings.displayName)
                    .split(/\s+/)
                    .filter(Boolean)
                    .slice(0, 2)
                    .map((p) => p[0]?.toUpperCase() ?? '')
                    .join('') || 'SO'}
                </button>
              </PopoverTrigger>
              <PopoverContent className="w-60 p-2">
                <div className="px-2.5 py-2 border-b border-border mb-1">
                  <div className="text-xs font-semibold truncate">
                    {user?.display_name ?? settings.displayName}
                  </div>
                  <div className="text-[11px] text-muted-foreground truncate">
                    {user?.email ?? settings.reviewerEmail}
                  </div>
                </div>
                <Link
                  to="/security-settings"
                  className="flex items-center gap-2 rounded-lg px-2.5 py-2 text-xs hover:bg-accent"
                >
                  <Lock className="h-3.5 w-3.5 text-muted-foreground" />
                  Account Security
                </Link>
                <Link
                  to="/settings"
                  className="flex items-center gap-2 rounded-lg px-2.5 py-2 text-xs hover:bg-accent"
                >
                  <Settings className="h-3.5 w-3.5 text-muted-foreground" />
                  Console Settings
                </Link>
                <Link
                  to="/approvals"
                  className="flex items-center gap-2 rounded-lg px-2.5 py-2 text-xs hover:bg-accent"
                >
                  <ShieldCheck className="h-3.5 w-3.5 text-muted-foreground" />
                  Approval Queue
                </Link>
                {authenticated && (
                  <button
                    type="button"
                    onClick={() => void logout()}
                    className="flex w-full items-center gap-2 rounded-lg px-2.5 py-2 text-xs text-[#B4333D] hover:bg-[#D9535D]/10 dark:text-[#F17E87]"
                  >
                    <LogOut className="h-3.5 w-3.5" />
                    Sign out
                  </button>
                )}
              </PopoverContent>
            </Popover>
          </div>
        </header>

        {/* Scrollable main content */}
        <main className="flex-1 overflow-y-auto overflow-x-hidden">
          <div className="mx-auto max-w-[1440px] p-4 sm:p-6 space-y-6">
            <Outlet />
          </div>
        </main>
      </div>

      <GlobalSearch open={searchOpen} onOpenChange={setSearchOpen} />
    </div>
  );
}
