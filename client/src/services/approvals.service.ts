import type {
  ApiResponse,
  ApprovalActionRequest,
  ApprovalRecord,
  PaginatedResponse,
  PaginationParams,
} from '@/types/api';
import { apiClient, apiUrl } from './api';

export async function listApprovals(
  params?: PaginationParams,
  signal?: AbortSignal
): Promise<PaginatedResponse<ApprovalRecord>> {
  const { data } = await apiClient.get<PaginatedResponse<ApprovalRecord>>(apiUrl('/approvals'), {
    params: { page: params?.page ?? 1, limit: params?.limit ?? 100 },
    signal,
  });
  return data;
}

export async function getApproval(id: string, signal?: AbortSignal): Promise<ApprovalRecord> {
  const { data } = await apiClient.get<ApiResponse<ApprovalRecord>>(
    apiUrl(`/approvals/${encodeURIComponent(id)}`),
    { signal }
  );
  return data.data;
}

export async function approveRequest(
  id: string,
  payload: ApprovalActionRequest
): Promise<ApprovalRecord> {
  const { data } = await apiClient.post<ApiResponse<ApprovalRecord>>(
    apiUrl(`/approvals/${encodeURIComponent(id)}/approve`),
    payload
  );
  return data.data;
}

export async function rejectRequest(
  id: string,
  payload: ApprovalActionRequest
): Promise<ApprovalRecord> {
  const { data } = await apiClient.post<ApiResponse<ApprovalRecord>>(
    apiUrl(`/approvals/${encodeURIComponent(id)}/reject`),
    payload
  );
  return data.data;
}
