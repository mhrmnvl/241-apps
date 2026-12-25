import {
  API_BASE_URL,
  clearSession,
  getAccessToken,
  handleRefreshFailure,
  refreshAccessToken,
  refreshSession,
  setAccessToken,
} from './auth-session'
import type { RefreshedUser } from './auth-session'
import { notifyIfOutage } from './notify-outage'
import { ServiceRequestError } from './request-error'
import type { ServiceErrorBody } from './request-error'

export interface FetchApiConfig {
  params?: Record<string, string | number | boolean | null | undefined>
  headers?: Record<string, string>
}

export interface FetchApiResponse<T> {
  data: T
  status: number
}

const SIGNED_IN_AUTH_PATHS = ['/auth/logout', '/auth/change-password']

function usesSession(path: string): boolean {
  return !path.includes('/auth/') || SIGNED_IN_AUTH_PATHS.includes(path)
}

function buildUrl(path: string, params?: FetchApiConfig['params']): string {
  const base = /^https?:\/\//i.test(path)
    ? path
    : `${API_BASE_URL}${path.startsWith('/') ? path : `/${path}`}`
  if (!params) return base
  const search = new URLSearchParams()
  for (const [key, value] of Object.entries(params)) {
    if (value === undefined || value === null) continue
    search.set(key, String(value))
  }
  const query = search.toString()
  if (!query) return base
  return `${base}${base.includes('?') ? '&' : '?'}${query}`
}

async function readBody(response: Response): Promise<unknown> {
  if (response.status === 204) return undefined
  const text = await response.text()
  if (!text) return undefined
  const contentType = response.headers.get('content-type') ?? ''
  if (contentType.includes('application/json')) {
    try {
      return JSON.parse(text) as unknown
    } catch {
      return text
    }
  }
  try {
    return JSON.parse(text) as unknown
  } catch {
    return text
  }
}

async function sendOnce(
  method: string,
  url: string,
  body: unknown,
  config: FetchApiConfig | undefined,
  token: string | null,
): Promise<Response> {
  const headers = new Headers(config?.headers)
  if (token) {
    headers.set('Authorization', `Bearer ${token}`)
  }
  let payload: BodyInit | undefined
  if (body instanceof FormData) {
    headers.delete('Content-Type')
    payload = body
  } else if (body !== undefined) {
    if (!headers.has('Content-Type')) {
      headers.set('Content-Type', 'application/json')
    }
    payload = JSON.stringify(body)
  }

  try {
    return await globalThis.fetch(url, {
      method,
      credentials: 'include',
      headers,
      body: payload,
    })
  } catch (error: unknown) {
    if (error instanceof ServiceRequestError) throw error
    const message = error instanceof Error ? error.message : 'Network Error'
    const wrapped = new ServiceRequestError(0, { message }, 'ERR_NETWORK')
    wrapped.cause = error
    throw wrapped
  }
}

async function request<T>(
  method: string,
  path: string,
  body?: unknown,
  config?: FetchApiConfig,
): Promise<FetchApiResponse<T>> {
  const url = buildUrl(path, config?.params)
  let response = await sendOnce(method, url, body, config, getAccessToken())

  if (response.status === 401 && usesSession(path)) {
    let newToken: string
    try {
      newToken = await refreshAccessToken()
    } catch (refreshError: unknown) {
      handleRefreshFailure(refreshError)
      const errBody = await readBody(response)
      throw new ServiceRequestError(
        response.status,
        errBody && typeof errBody === 'object'
          ? (errBody as ServiceErrorBody)
          : {},
      )
    }
    response = await sendOnce(method, url, body, config, newToken)
  }

  const parsed = await readBody(response)
  if (!response.ok) {
    const errBody: ServiceErrorBody =
      parsed && typeof parsed === 'object'
        ? (parsed as ServiceErrorBody)
        : typeof parsed === 'string' && parsed
          ? { message: parsed }
          : {}
    throw new ServiceRequestError(response.status, errBody)
  }

  return { data: parsed as T, status: response.status }
}

async function restoreSession(): Promise<RefreshedUser | null> {
  try {
    return (await refreshSession()).user
  } catch (error: unknown) {
    if (notifyIfOutage(error)) return null
    clearSession()
    return null
  }
}

const api = {
  get: <T>(path: string, config?: FetchApiConfig) =>
    request<T>('GET', path, undefined, config),
  post: <T>(path: string, body?: unknown, config?: FetchApiConfig) =>
    request<T>('POST', path, body, config),
  put: <T>(path: string, body?: unknown, config?: FetchApiConfig) =>
    request<T>('PUT', path, body, config),
  patch: <T>(path: string, body?: unknown, config?: FetchApiConfig) =>
    request<T>('PATCH', path, body, config),
  delete: <T>(path: string, config?: FetchApiConfig) =>
    request<T>('DELETE', path, undefined, config),
}

export default api
export {
  API_BASE_URL,
  clearSession,
  getAccessToken,
  restoreSession,
  setAccessToken,
}
