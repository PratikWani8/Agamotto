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
    // Never restore authentication tokens from localStorage.
    return { ...defaultSettings, ...parsed, apiAuthToken: '' };
  } catch {
    return { ...defaultSettings };
  }
}

export function saveSettings(settings: UserSettings): void {
  try {
    // Strip apiAuthToken so secrets are never persisted in browser storage.
    const { apiAuthToken: _ignored, ...safeSettings } = settings;
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(safeSettings));
  } catch {
    // Ignore storage quota errors gracefully.
  }
}

function isAllowedHttpUrl(value: string): boolean {
  try {
    const u = new URL(value);
    return u.protocol === 'https:' || u.protocol === 'http:';
  } catch {
    return false;
  }
}

function isAllowedWsUrl(value: string): boolean {
  try {
    const u = new URL(value);
    return u.protocol === 'wss:' || u.protocol === 'ws:';
  } catch {
    return false;
  }
}

export function getEffectiveApiBaseUrl(): string {
  const settings = loadSettings();
  const override = settings.apiBaseUrlOverride.trim();
  const candidate = override && isAllowedHttpUrl(override) ? override : DEFAULT_API_BASE_URL;
  return candidate.replace(/\/+$/, '');
}

export function getEffectiveRootUrl(): string {
  const apiBase = getEffectiveApiBaseUrl();
  return apiBase.replace(/\/api\/v1\/?$/, '');
}

export function getEffectiveWsUrl(): string {
  const settings = loadSettings();
  const override = settings.wsUrlOverride.trim();
  return override && isAllowedWsUrl(override) ? override : DEFAULT_WS_URL;
}

export function applyTheme(theme: ThemeMode): void {
  const root = document.documentElement;
  const prefersDark =
    typeof window !== 'undefined' &&
    window.matchMedia('(prefers-color-scheme: dark)').matches;
  const shouldDark = theme === 'dark' || (theme === 'system' && prefersDark);
  root.classList.toggle('dark', shouldDark);
}
