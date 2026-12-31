import {
  Activity,
  Bot,
  FileSearch,
  GitBranch,
  History,
  LayoutDashboard,
  Lock,
  Plug,
  Scale,
  ScrollText,
  Settings,
  ShieldAlert,
  ShieldCheck,
  type LucideIcon,
} from 'lucide-react';

export interface NavItem {
  label: string;
  path: string;
  icon: LucideIcon;
  description: string;
}

export interface NavGroup {
  title: string;
  items: NavItem[];
}

export const navGroups: NavGroup[] = [
  {
    title: 'OVERVIEW',
    items: [
      {
        label: 'Dashboard',
        path: '/dashboard',
        icon: LayoutDashboard,
        description: 'Security telemetry and posture overview',
      },
    ],
  },
  {
    title: 'SECURITY',
    items: [
      {
        label: 'Live Monitoring',
        path: '/monitoring',
        icon: Activity,
        description: 'Real-time event stream over WebSocket',
      },
      {
        label: 'AI Agents',
        path: '/agents',
        icon: Bot,
        description: 'Registered coding agents and status',
      },
      {
        label: 'Sessions',
        path: '/sessions',
        icon: History,
        description: 'Agent execution sessions and taint state',
      },
      {
        label: 'File Lineage',
        path: '/lineage',
        icon: GitBranch,
        description: 'Interactive provenance graph explorer',
      },
      {
        label: 'Security Decisions',
        path: '/decisions',
        icon: Scale,
        description: 'Deterministic ACT / ASK / REFUSE history',
      },
      {
        label: 'Approval Queue',
        path: '/approvals',
        icon: ShieldCheck,
        description: 'Human review for high-impact actions',
      },
    ],
  },
  {
    title: 'INTELLIGENCE',
    items: [
      {
        label: 'Threat Sources',
        path: '/sources',
        icon: ShieldAlert,
        description: 'Untrusted inputs and source trust labels',
      },
      {
        label: 'Policy Engine',
        path: '/policies',
        icon: FileSearch,
        description: 'Read-only 2×2 policy matrix and rules',
      },
      {
        label: 'Audit Logs',
        path: '/audit',
        icon: ScrollText,
        description: 'Tamper-evident SHA-256 hash chain log',
      },
    ],
  },
  {
    title: 'SYSTEM',
    items: [
      {
        label: 'Integrations',
        path: '/integrations',
        icon: Plug,
        description: 'Claude Code & Antigravity hook setup',
      },
      {
        label: 'Account Security',
        path: '/security-settings',
        icon: Lock,
        description: 'MFA, recovery codes, passkeys, and sessions',
      },
      {
        label: 'Settings',
        path: '/settings',
        icon: Settings,
        description: 'Workspace, theme, and server connection',
      },
    ],
  },
];

export const allNavItems: NavItem[] = navGroups.flatMap((g) => g.items);

export function findNavItem(pathname: string): NavItem {
  if (pathname === '/dashboard' || pathname === '/') return allNavItems[0];
  return (
    allNavItems.find((item) => item.path !== '/dashboard' && pathname.startsWith(item.path)) ??
    allNavItems[0]
  );
}
