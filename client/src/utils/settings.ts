export type ThemeMode = 'light' | 'dark' | 'system';

export interface UserSettings {
  displayName: string;
  reviewerEmail: string;
  defaultWorkspace: string;
  theme: ThemeMode;
  autoRefreshLive: boolean;
  liveRefreshIntervalMs: number;
  notifyOnRefuse: boolean;
  notifyOnApproval: boolean;
  notifyOnTaint: boolean;
  apiBaseUrlOverride: string;
  wsUrlOverride: string;
  apiAuthToken: string;
}

const STORAGE_KEY = 'agamotto.settings.v1';

export const DEFAULT_API_BASE_URL =
  import.meta.env.VITE_API_BASE_URL?.toString().trim() || 'http://localhost:8000/api/v1';

export const DEFAULT_WS_URL =
  import.meta.env.VITE_WS_URL?.toString().trim() || 'ws://localhost:8000/ws';

export const defaultSettings: UserSettings = {
  displayName: 'Security Operator',
  reviewerEmail: 'operator@local.dev',
  defaultWorkspace: '',
  theme: 'light',
  autoRefreshLive: true,
  liveRefreshIntervalMs: 10000,
  notifyOnRefuse: true,
  notifyOnApproval: true,
  notifyOnTaint: true,
  apiBaseUrlOverride: '',
  wsUrlOverride: '',
  apiAuthToken: '',
};

export function loadSettings(): UserSettings {
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (!raw) return { ...defaultSettings };
    const parsed = JSON.parse(raw) as Partial<UserSettings>;
    return { ...defaultSettings, ...parsed };
  } catch {
    return { ...defaultSettings };
  }
}

export function saveSettings(settings: UserSettings): void {
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
  } catch {
    // Ignore storage quota errors gracefully.
  }
}

export function getEffectiveApiBaseUrl(): string {
  const settings = loadSettings();
  const base = (settings.apiBaseUrlOverride.trim() || DEFAULT_API_BASE_URL).replace(/\/+$/, '');
  return base;
}

export function getEffectiveRootUrl(): string {
  const apiBase = getEffectiveApiBaseUrl();
  return apiBase.replace(/\/api\/v1\/?$/, '');
}

export function getEffectiveWsUrl(): string {
  const settings = loadSettings();
  return settings.wsUrlOverride.trim() || DEFAULT_WS_URL;
}

export function applyTheme(theme: ThemeMode): void {
  const root = document.documentElement;
  const prefersDark =
    typeof window !== 'undefined' &&
    window.matchMedia('(prefers-color-scheme: dark)').matches;
  const shouldDark = theme === 'dark' || (theme === 'system' && prefersDark);
  root.classList.toggle('dark', shouldDark);
}
