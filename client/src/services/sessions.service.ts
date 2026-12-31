import type {
  ApiResponse,
  AuditEvent,
  PaginatedResponse,
  PaginationParams,
  Session,
} from '@/types/api';
import { apiClient, apiUrl } from './api';

export async function listSessions(
  params?: PaginationParams,
  signal?: AbortSignal
): Promise<PaginatedResponse<Session>> {
  const { data } = await apiClient.get<PaginatedResponse<Session>>(apiUrl('/sessions'), {
    params: { page: params?.page ?? 1, limit: params?.limit ?? 100 },
    signal,
  });
  return data;
}

export async function getSession(id: string, signal?: AbortSignal): Promise<Session> {
  const { data } = await apiClient.get<ApiResponse<Session>>(
    apiUrl(`/sessions/${encodeURIComponent(id)}`),
    { signal }
  );
  return data.data;
}

export async function getSessionEvents(
  id: string,
  params?: PaginationParams,
  signal?: AbortSignal
): Promise<PaginatedResponse<AuditEvent>> {
  const { data } = await apiClient.get<PaginatedResponse<AuditEvent>>(
    apiUrl(`/sessions/${encodeURIComponent(id)}/events`),
    {
      params: { page: params?.page ?? 1, limit: params?.limit ?? 100 },
      signal,
    }
  );
  return data;
}
