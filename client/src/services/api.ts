import axios, { AxiosError, type AxiosInstance, type InternalAxiosRequestConfig } from 'axios';
import type { ApiErrorResponse, HealthResponse } from '@/types/api';
import { getEffectiveApiBaseUrl, getEffectiveRootUrl } from '@/utils/settings';

// Strictly in-memory CSRF token (never stored in localStorage or sessionStorage).
let inMemoryCsrfToken: string | null = null;
let onUnauthorizedCallback: (() => void) | null = null;

export function setInMemoryCsrfToken(token: string | null): void {
  inMemoryCsrfToken = token;
}

export function setUnauthorizedHandler(handler: (() => void) | null): void {
  onUnauthorizedCallback = handler;
}

export class ApiClientError extends Error {
  public readonly status?: number;
  public readonly code: string;
  public readonly isNetworkError: boolean;
  public readonly isNotFound: boolean;
  public readonly isUnavailable: boolean;

  constructor(options: {
    message: string;
    code?: string;
    status?: number;
    isNetworkError?: boolean;
  }) {
    super(options.message);
    this.name = 'ApiClientError';
    this.status = options.status;
    this.code = options.code ?? 'REQUEST_ERROR';
    this.isNetworkError = Boolean(options.isNetworkError);
    this.isNotFound = options.status === 404;
    this.isUnavailable =
      Boolean(options.isNetworkError) ||
      options.status === 501 ||
      options.status === 502 ||
      options.status === 503 ||
      options.status === 504;
  }
}

function normalizeAxiosError(error: unknown): ApiClientError {
  if (error instanceof ApiClientError) return error;

  if (axios.isCancel(error)) {
    return new ApiClientError({
      message: 'Request cancelled',
      code: 'CANCELLED',
    });
  }

  if (axios.isAxiosError(error)) {
    const axiosErr = error as AxiosError<ApiErrorResponse>;
    const status = axiosErr.response?.status;
    const body = axiosErr.response?.data;

    if (body && typeof body === 'object' && 'error' in body && body.error?.message) {
      return new ApiClientError({
        message: body.error.message,
        code: body.error.code || 'API_ERROR',
        status,
      });
    }

    if (!axiosErr.response) {
      return new ApiClientError({
        message:
          axiosErr.code === 'ECONNABORTED'
            ? 'Request timed out waiting for the Agamotto server.'
            : 'Unable to reach the Agamotto backend server. Verify the server is running.',
        code: axiosErr.code || 'NETWORK_ERROR',
        isNetworkError: true,
      });
    }

    return new ApiClientError({
      message: axiosErr.message || `Request failed with status ${status}`,
      code: status === 401 ? 'UNAUTHORIZED' : status === 404 ? 'NOT_FOUND' : 'HTTP_ERROR',
      status,
    });
  }

  return new ApiClientError({
    message: error instanceof Error ? error.message : 'An unexpected error occurred',
    code: 'UNKNOWN_ERROR',
  });
}

function attachInterceptors(instance: AxiosInstance): AxiosInstance {
  instance.interceptors.request.use((config: InternalAxiosRequestConfig) => {
    const method = (config.method ?? 'get').toUpperCase();
    if (
      inMemoryCsrfToken &&
      (method === 'POST' || method === 'PUT' || method === 'PATCH' || method === 'DELETE')
    ) {
      config.headers['X-CSRF-Token'] = inMemoryCsrfToken;
    }
    return config;
  });

  instance.interceptors.response.use(
    (response) => response,
    (error) => {
      const normalized = normalizeAxiosError(error);
      const reqUrl = String((error as AxiosError)?.config?.url ?? '');
      // Trigger session expiry handler only for non-auth-entry endpoints.
      if (
        normalized.status === 401 &&
        !reqUrl.includes('/auth/login') &&
        !reqUrl.includes('/auth/mfa/verify') &&
        !reqUrl.includes('/auth/me') &&
        !reqUrl.includes('/auth/step-up') &&
        onUnauthorizedCallback
      ) {
        onUnauthorizedCallback();
      }
      return Promise.reject(normalized);
    }
  );

  return instance;
}

export const apiClient = attachInterceptors(
  axios.create({
    timeout: 15000,
    withCredentials: true,
    headers: {
      Accept: 'application/json',
      'Content-Type': 'application/json',
    },
  })
);

export function apiUrl(path: string): string {
  const normalized = path.startsWith('/') ? path : `/${path}`;
  return `${getEffectiveApiBaseUrl()}${normalized}`;
}

export function rootUrl(path: string): string {
  const normalized = path.startsWith('/') ? path : `/${path}`;
  return `${getEffectiveRootUrl()}${normalized}`;
}

export async function fetchHealth(signal?: AbortSignal): Promise<HealthResponse> {
  try {
    const response = await apiClient.get<HealthResponse>(rootUrl('/health'), {
      signal,
      timeout: 5000,
      validateStatus: (status) => status === 200 || status === 503,
    });
    return response.data;
  } catch (err) {
    throw normalizeAxiosError(err);
  }
}
