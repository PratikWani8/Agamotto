import type {
  ApiResponse,
  DecisionRecord,
  PaginatedResponse,
  PaginationParams,
} from '@/types/api';
import { apiClient, apiUrl } from './api';

export async function listDecisions(
  params?: PaginationParams,
  signal?: AbortSignal
): Promise<PaginatedResponse<DecisionRecord>> {
  const { data } = await apiClient.get<PaginatedResponse<DecisionRecord>>(apiUrl('/decisions'), {
    params: { page: params?.page ?? 1, limit: params?.limit ?? 100 },
    signal,
  });
  return data;
}

export async function getDecision(id: string, signal?: AbortSignal): Promise<DecisionRecord> {
  const { data } = await apiClient.get<ApiResponse<DecisionRecord>>(
    apiUrl(`/decisions/${encodeURIComponent(id)}`),
    { signal }
  );
  return data.data;
}
