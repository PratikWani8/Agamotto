import type {
  ApiResponse,
  AuditEvent,
  AuditIntegrityReport,
  AuditQuery,
  IntegrationRecord,
  PaginatedResponse,
  PaginationParams,
  PolicyRule,
} from '@/types/api';
import { apiClient, apiUrl } from './api';

export async function listAuditEvents(
  query?: AuditQuery,
  signal?: AbortSignal
): Promise<PaginatedResponse<AuditEvent>> {
  const params: Record<string, string | number> = {
    page: query?.page ?? 1,
    limit: query?.limit ?? 20,
  };
  if (query?.agent_id) params.agent_id = query.agent_id;
  if (query?.session_id) params.session_id = query.session_id;
  if (query?.decision) params.decision = query.decision;
  if (query?.category) params.category = query.category;
  if (query?.from) params.from = query.from;
  if (query?.to) params.to = query.to;

  const { data } = await apiClient.get<PaginatedResponse<AuditEvent>>(apiUrl('/audit-events'), {
    params,
    signal,
  });
  return data;
}

export async function getAuditEvent(id: string, signal?: AbortSignal): Promise<AuditEvent> {
  const { data } = await apiClient.get<ApiResponse<AuditEvent>>(
    apiUrl(`/audit-events/${encodeURIComponent(id)}`),
    { signal }
  );
  return data.data;
}

export async function verifyAuditIntegrity(signal?: AbortSignal): Promise<AuditIntegrityReport> {
  const { data } = await apiClient.get<ApiResponse<AuditIntegrityReport>>(
    apiUrl('/audit-events/verify'),
    { signal }
  );
  return data.data;
}

export async function listPolicies(
  params?: PaginationParams,
  signal?: AbortSignal
): Promise<PaginatedResponse<PolicyRule>> {
  const { data } = await apiClient.get<PaginatedResponse<PolicyRule>>(apiUrl('/policies'), {
    params: { page: params?.page ?? 1, limit: params?.limit ?? 100 },
    signal,
  });
  return data;
}

export async function listIntegrations(
  params?: PaginationParams,
  signal?: AbortSignal
): Promise<PaginatedResponse<IntegrationRecord>> {
  const { data } = await apiClient.get<PaginatedResponse<IntegrationRecord>>(
    apiUrl('/integrations'),
    {
      params: { page: params?.page ?? 1, limit: params?.limit ?? 100 },
      signal,
    }
  );
  return data;
}
