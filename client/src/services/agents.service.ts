import type {
  Agent,
  ApiResponse,
  PaginatedResponse,
  PaginationParams,
  Session,
} from '@/types/api';
import { apiClient, apiUrl } from './api';

export async function listAgents(
  params?: PaginationParams,
  signal?: AbortSignal
): Promise<PaginatedResponse<Agent>> {
  const { data } = await apiClient.get<PaginatedResponse<Agent>>(apiUrl('/agents'), {
    params: { page: params?.page ?? 1, limit: params?.limit ?? 100 },
    signal,
  });
  return data;
}

export async function getAgent(id: string, signal?: AbortSignal): Promise<Agent> {
  const { data } = await apiClient.get<ApiResponse<Agent>>(
    apiUrl(`/agents/${encodeURIComponent(id)}`),
    { signal }
  );
  return data.data;
}

export async function getAgentSessions(
  id: string,
  params?: PaginationParams,
  signal?: AbortSignal
): Promise<PaginatedResponse<Session>> {
  const { data } = await apiClient.get<PaginatedResponse<Session>>(
    apiUrl(`/agents/${encodeURIComponent(id)}/sessions`),
    {
      params: { page: params?.page ?? 1, limit: params?.limit ?? 100 },
      signal,
    }
  );
  return data;
}
