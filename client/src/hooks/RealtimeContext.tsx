import React, { createContext, useCallback, useContext, useEffect, useRef, useState } from 'react';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { toast } from 'sonner';
import { fetchHealth } from '@/services/api';
import type { HealthResponse, WsEvent } from '@/types/api';
import { getEffectiveWsUrl } from '@/utils/settings';
import { queryKeys } from './queryKeys';
import { useSettings } from './SettingsContext';
import { useAuth } from '@/auth/AuthContext';

export type WsConnectionStatus = 'connecting' | 'connected' | 'disconnected' | 'reconnecting';

export interface NotificationItem {
  id: string;
  event: string;
  title: string;
  description: string;
  severity: 'info' | 'warning' | 'danger' | 'success';
  timestamp: string;
  read: boolean;
}

interface RealtimeContextValue {
  health: HealthResponse | null;
  healthLoading: boolean;
  healthError: Error | null;
  backendConnected: boolean;
  securityEngineStatus: 'running' | 'unavailable' | 'unknown';
  refetchHealth: () => void;

  wsStatus: WsConnectionStatus;
  liveEvents: WsEvent[];
  lastEventAt: string | null;
  clearLiveEvents: () => void;
  reconnectWs: () => void;

  notifications: NotificationItem[];
  unreadCount: number;
  markAllRead: () => void;
  markRead: (id: string) => void;
}

const RealtimeContext = createContext<RealtimeContextValue | null>(null);
const MAX_LIVE_EVENTS = 150;
const MAX_NOTIFICATIONS = 40;

function toNotification(wsEvent: WsEvent): NotificationItem | null {
  const d = wsEvent.data ?? {};
  const id = `${wsEvent.event}-${wsEvent.timestamp}-${Math.random().toString(36).slice(2, 7)}`;

  switch (wsEvent.event) {
    case 'security.operation.refused':
      return {
        id,
        event: wsEvent.event,
        title: 'Operation refused',
        description: `${String(d.agent_id ?? 'Agent')} attempted ${String(d.operation ?? 'operation')}`,
        severity: 'danger',
        timestamp: wsEvent.timestamp,
        read: false,
      };
    case 'approval.requested':
      return {
        id,
        event: wsEvent.event,
        title: 'Approval required',
        description: `${String(d.operation ?? 'Operation')} requested by ${String(d.agent_id ?? 'agent')}`,
        severity: 'warning',
        timestamp: wsEvent.timestamp,
        read: false,
      };
    case 'approval.resolved':
      return {
        id,
        event: wsEvent.event,
        title: `Approval ${String(d.status ?? 'resolved').toLowerCase()}`,
        description: `${String(d.approval_id ?? '')} reviewed by ${String(d.reviewer ?? 'operator')}`,
        severity: d.status === 'APPROVED' ? 'success' : 'info',
        timestamp: wsEvent.timestamp,
        read: false,
      };
    case 'session.tainted':
    case 'file.tainted':
      return {
        id,
        event: wsEvent.event,
        title: wsEvent.event === 'session.tainted' ? 'Session tainted' : 'File tainted',
        description: String(d.relative_path ?? d.session_id ?? 'Untrusted data propagated'),
        severity: 'warning',
        timestamp: wsEvent.timestamp,
        read: false,
      };
    case 'agent.connected':
      return {
        id,
        event: wsEvent.event,
        title: 'Agent registered',
        description: `${String(d.name ?? d.agent_id ?? 'Agent')} reported activity`,
        severity: 'info',
        timestamp: wsEvent.timestamp,
        read: false,
      };
    default:
      return null;
  }
}

export function RealtimeProvider({ children }: { children: React.ReactNode }) {
  const queryClient = useQueryClient();
  const { settings } = useSettings();
  const { authEnabled, authenticated, refreshAuth } = useAuth();
  const canConnectWs = !authEnabled || authenticated;

  const healthQuery = useQuery({
    queryKey: [...queryKeys.health, settings.apiBaseUrlOverride],
    queryFn: ({ signal }) => fetchHealth(signal),
    refetchInterval: 15000,
    retry: 1,
    staleTime: 5000,
  });

  const health = healthQuery.data ?? null;
  const backendConnected = !healthQuery.isError && Boolean(health);
  const securityEngineStatus: 'running' | 'unavailable' | 'unknown' = !backendConnected
    ? 'unknown'
    : health?.security_engine === 'running'
      ? 'running'
      : 'unavailable';

  const [wsStatus, setWsStatus] = useState<WsConnectionStatus>('connecting');
  const [liveEvents, setLiveEvents] = useState<WsEvent[]>([]);
  const [lastEventAt, setLastEventAt] = useState<string | null>(null);
  const [notifications, setNotifications] = useState<NotificationItem[]>([]);
  const [reconnectSeed, setReconnectSeed] = useState(0);

  const wsRef = useRef<WebSocket | null>(null);
  const retryTimerRef = useRef<number | null>(null);
  const retryAttemptRef = useRef(0);
  const settingsRef = useRef(settings);
  settingsRef.current = settings;

  const invalidateForEvent = useCallback(
    (eventName: string) => {
      if (eventName.startsWith('agent.')) {
        void queryClient.invalidateQueries({ queryKey: ['agents'] });
        void queryClient.invalidateQueries({ queryKey: queryKeys.dashboard });
      } else if (eventName.startsWith('session.')) {
        void queryClient.invalidateQueries({ queryKey: ['sessions'] });
        void queryClient.invalidateQueries({ queryKey: ['lineage'] });
        void queryClient.invalidateQueries({ queryKey: queryKeys.dashboard });
      } else if (eventName.startsWith('file.')) {
        void queryClient.invalidateQueries({ queryKey: ['files'] });
        void queryClient.invalidateQueries({ queryKey: ['lineage'] });
        void queryClient.invalidateQueries({ queryKey: queryKeys.dashboard });
      } else if (eventName.startsWith('security.')) {
        void queryClient.invalidateQueries({ queryKey: ['decisions'] });
        void queryClient.invalidateQueries({ queryKey: ['audit-events'] });
        void queryClient.invalidateQueries({ queryKey: ['lineage'] });
        void queryClient.invalidateQueries({ queryKey: queryKeys.dashboard });
      } else if (eventName.startsWith('approval.')) {
        void queryClient.invalidateQueries({ queryKey: ['approvals'] });
        void queryClient.invalidateQueries({ queryKey: ['decisions'] });
        void queryClient.invalidateQueries({ queryKey: ['audit-events'] });
        void queryClient.invalidateQueries({ queryKey: queryKeys.dashboard });
      }
    },
    [queryClient]
  );

  useEffect(() => {
    if (!canConnectWs) {
      setWsStatus('disconnected');
      return;
    }
    let unmounted = false;

    const connect = () => {
      if (unmounted) return;
      const url = getEffectiveWsUrl();
      setWsStatus(retryAttemptRef.current > 0 ? 'reconnecting' : 'connecting');

      let socket: WebSocket;
      try {
        socket = new WebSocket(url);
      } catch {
        setWsStatus('disconnected');
        return;
      }
      wsRef.current = socket;

      socket.onopen = () => {
        if (unmounted) return;
        retryAttemptRef.current = 0;
        setWsStatus('connected');
      };

      socket.onmessage = (message) => {
        if (unmounted) return;
        try {
          const parsed = JSON.parse(String(message.data)) as WsEvent;
          if (!parsed || typeof parsed.event !== 'string') return;
          if (parsed.event === 'system.pong') return;
          if (parsed.event === 'auth.session.expired') {
            void refreshAuth();
            socket.close();
            return;
          }

          setLastEventAt(parsed.timestamp || new Date().toISOString());
          if (parsed.event !== 'system.connected') {
            setLiveEvents((prev) => [parsed, ...prev].slice(0, MAX_LIVE_EVENTS));
            invalidateForEvent(parsed.event);

            const notif = toNotification(parsed);
            if (notif) {
              setNotifications((prev) => [notif, ...prev].slice(0, MAX_NOTIFICATIONS));
              const cfg = settingsRef.current;
              if (parsed.event === 'security.operation.refused' && cfg.notifyOnRefuse) {
                toast.error(notif.title, { description: notif.description });
              } else if (parsed.event === 'approval.requested' && cfg.notifyOnApproval) {
                toast.warning(notif.title, { description: notif.description });
              } else if (
                (parsed.event === 'session.tainted' || parsed.event === 'file.tainted') &&
                cfg.notifyOnTaint
              ) {
                toast.warning(notif.title, { description: notif.description });
              }
            }
          }
        } catch {
          // Ignore malformed frames safely.
        }
      };

      socket.onerror = () => {
        // Error is followed by onclose which handles backoff.
      };

      socket.onclose = () => {
        if (unmounted) return;
        setWsStatus('disconnected');
        const delay = Math.min(30000, 1500 * Math.pow(1.6, retryAttemptRef.current));
        retryAttemptRef.current += 1;
        retryTimerRef.current = window.setTimeout(connect, delay);
      };
    };

    connect();

    return () => {
      unmounted = true;
      if (retryTimerRef.current !== null) {
        window.clearTimeout(retryTimerRef.current);
      }
      if (wsRef.current) {
        wsRef.current.close();
        wsRef.current = null;
      }
    };
  }, [canConnectWs, invalidateForEvent, reconnectSeed, refreshAuth, settings.wsUrlOverride]);

  const clearLiveEvents = useCallback(() => setLiveEvents([]), []);
  const reconnectWs = useCallback(() => {
    retryAttemptRef.current = 0;
    setReconnectSeed((s) => s + 1);
  }, []);

  const markAllRead = useCallback(() => {
    setNotifications((prev) => prev.map((n) => ({ ...n, read: true })));
  }, []);

  const markRead = useCallback((id: string) => {
    setNotifications((prev) => prev.map((n) => (n.id === id ? { ...n, read: true } : n)));
  }, []);

  const unreadCount = notifications.filter((n) => !n.read).length;

  return (
    <RealtimeContext.Provider
      value={{
        health,
        healthLoading: healthQuery.isLoading,
        healthError: (healthQuery.error as Error) ?? null,
        backendConnected,
        securityEngineStatus,
        refetchHealth: () => void healthQuery.refetch(),
        wsStatus,
        liveEvents,
        lastEventAt,
        clearLiveEvents,
        reconnectWs,
        notifications,
        unreadCount,
        markAllRead,
        markRead,
      }}
    >
      {children}
    </RealtimeContext.Provider>
  );
}

export function useRealtime() {
  const ctx = useContext(RealtimeContext);
  if (!ctx) throw new Error('useRealtime must be used inside RealtimeProvider');
  return ctx;
}
