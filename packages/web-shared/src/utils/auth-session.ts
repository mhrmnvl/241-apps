import { toast } from 'vue-sonner'
import { AUTH_USER_STORAGE_KEY } from '../constants/storage'
import { notifyIfOutage } from './notify-outage'
import { ServiceRequestError } from './request-error'
import type { ServiceErrorBody } from './request-error'

export interface RefreshedUser {
  id: string
  username: string
  isActive: boolean
}

export interface RefreshTokenResponse {
  data?: { accessToken?: string; user?: RefreshedUser }
  accessToken?: string
  user?: RefreshedUser
}

const API_BASE_URL = (import.meta.env.VITE_API_BASE_URL ?? '').replace(
  /\/+$/,
  '',
)

interface RefreshedSession {
  token: string
  user: RefreshedUser | null
}

let accessToken: string | null = null
let inflight: Promise<RefreshedSession> | null = null
const handled = new WeakSet<object>()

function getAccessToken(): string | null {
  return accessToken?.trim() ? accessToken : null
}

function setAccessToken(token: string) {
  accessToken = token
}

function clearSession() {
  accessToken = null
  if (typeof window !== 'undefined') {
    window.localStorage.removeItem(AUTH_USER_STORAGE_KEY)
  }
}

async function parseJsonSafe(
  response: Response,
): Promise<RefreshTokenResponse & ServiceErrorBody> {
  const text = await response.text()
  if (!text) return {}
  try {
    return JSON.parse(text) as RefreshTokenResponse & ServiceErrorBody
  } catch {
    return { message: text }
  }
}

function refreshSession(): Promise<RefreshedSession> {
  inflight ??= globalThis
    .fetch(`${API_BASE_URL}/auth/refresh`, {
      method: 'POST',
      credentials: 'include',
      headers: { 'Content-Type': 'application/json' },
      body: '{}',
    })
    .catch((error: unknown) => {
      if (error instanceof ServiceRequestError) throw error
      const message = error instanceof Error ? error.message : 'Network Error'
      const wrapped = new ServiceRequestError(0, { message }, 'ERR_NETWORK')
      wrapped.cause = error
      throw wrapped
    })
    .then(async (res) => {
      const payload = await parseJsonSafe(res)
      if (!res.ok) throw new ServiceRequestError(res.status, payload)
      const token = payload.data?.accessToken ?? payload.accessToken
      if (!token) throw new Error('No access token in refresh response')
      setAccessToken(token)
      return { token, user: payload.data?.user ?? payload.user ?? null }
    })
    .finally(() => {
      inflight = null
    })
  return inflight
}

async function restoreSession(): Promise<RefreshedUser | null> {
  try {
    return (await refreshSession()).user
  } catch (error: unknown) {
    if (!notifyIfOutage(error)) clearSession()
    return null
  }
}

async function refreshAccessToken(): Promise<string> {
  return (await refreshSession()).token
}

function loginAddress({ pathname, search, hash }: Location): string {
  if (pathname === '/oauth/callback') return '/login'
  const here = new URLSearchParams({ redirect: pathname + search + hash })
  return `/login?${here.toString()}`
}

function handleRefreshFailure(error: unknown) {
  if (typeof error === 'object' && error !== null) {
    if (handled.has(error)) return
    handled.add(error)
  }

  if (notifyIfOutage(error)) return

  clearSession()
  toast.error('Sesi Anda telah berakhir. Silakan login kembali.', {
    duration: 4000,
  })
  setTimeout(() => {
    if (window.location.pathname !== '/login') {
      window.location.href = loginAddress(window.location)
    }
  }, 1500)
}

export {
  API_BASE_URL,
  clearSession,
  getAccessToken,
  handleRefreshFailure,
  refreshAccessToken,
  restoreSession,
  setAccessToken,
}
