import type { ApiResponse, DashboardOverview } from '@/types/api';
import { apiClient, apiUrl } from './api';

export async function getDashboardOverview(signal?: AbortSignal): Promise<DashboardOverview> {
  const { data } = await apiClient.get<ApiResponse<DashboardOverview>>(
    apiUrl('/dashboard/overview'),
    { signal }
  );
  return data.data;
}
