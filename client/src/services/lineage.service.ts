import type {
  ApiResponse,
  FileRecord,
  LineageFilter,
  LineageGraph,
  LineageRecord,
  PaginatedResponse,
  PaginationParams,
  SourceRecord,
} from '@/types/api';
import { apiClient, apiUrl } from './api';

export async function listSources(
  params?: PaginationParams,
  signal?: AbortSignal
): Promise<PaginatedResponse<SourceRecord>> {
  const { data } = await apiClient.get<PaginatedResponse<SourceRecord>>(apiUrl('/sources'), {
    params: { page: params?.page ?? 1, limit: params?.limit ?? 100 },
    signal,
  });
  return data;
}

export async function getSource(id: string, signal?: AbortSignal): Promise<SourceRecord> {
  const { data } = await apiClient.get<ApiResponse<SourceRecord>>(
    apiUrl(`/sources/${encodeURIComponent(id)}`),
    { signal }
  );
  return data.data;
}

export async function listFiles(
  params?: PaginationParams,
  signal?: AbortSignal
): Promise<PaginatedResponse<FileRecord>> {
  const { data } = await apiClient.get<PaginatedResponse<FileRecord>>(apiUrl('/files'), {
    params: { page: params?.page ?? 1, limit: params?.limit ?? 100 },
    signal,
  });
  return data;
}

export async function getFile(id: string, signal?: AbortSignal): Promise<FileRecord> {
  const { data } = await apiClient.get<ApiResponse<FileRecord>>(
    apiUrl(`/files/${encodeURIComponent(id)}`),
    { signal }
  );
  return data.data;
}

export async function getFileLineage(id: string, signal?: AbortSignal): Promise<LineageGraph> {
  const { data } = await apiClient.get<ApiResponse<LineageGraph>>(
    apiUrl(`/files/${encodeURIComponent(id)}/lineage`),
    { signal }
  );
  return data.data;
}

export async function getLineage(
  filter?: LineageFilter,
  signal?: AbortSignal
): Promise<LineageGraph> {
  const cleanParams: Record<string, string> = {};
  if (filter) {
    Object.entries(filter).forEach(([key, value]) => {
      if (value && value.trim()) cleanParams[key] = value.trim();
    });
  }
  const { data } = await apiClient.get<ApiResponse<LineageGraph>>(apiUrl('/lineage'), {
    params: cleanParams,
    signal,
  });
  return data.data;
}

export async function getLineageById(id: string, signal?: AbortSignal): Promise<LineageRecord> {
  const { data } = await apiClient.get<ApiResponse<LineageRecord>>(
    apiUrl(`/lineage/${encodeURIComponent(id)}`),
    { signal }
  );
  return data.data;
}
