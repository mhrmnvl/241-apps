import { toast } from 'vue-sonner'
import { AUTH_USER_STORAGE_KEY } from '../constants/storage'
import { notifyIfOutage } from './notify-outage'
import { ServiceRequestError } from './request-error'
import type { ServiceErrorBody } from './request-error'

export interface RefreshedUser {
  id: string
  identifier: string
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

async function parseJsonSafe(response: Response): Promise<unknown> {
  const text = await response.text()
  if (!text) return undefined
  try {
    return JSON.parse(text) as unknown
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
      if (!res.ok) {
        const body =
          payload && typeof payload === 'object'
            ? (payload as ServiceErrorBody)
            : {}
        throw new ServiceRequestError(res.status, body)
      }
      const parsed = (payload ?? {}) as RefreshTokenResponse
      const token = parsed.data?.accessToken ?? parsed.accessToken
      if (!token) throw new Error('No access token in refresh response')
      setAccessToken(token)
      return { token, user: parsed.data?.user ?? parsed.user ?? null }
    })
    .finally(() => {
      inflight = null
    })
  return inflight
}

async function refreshAccessToken(): Promise<string> {
  return (await refreshSession()).token
}

function handleRefreshFailure(error: unknown) {
  if (typeof error === 'object' && error !== null) {
    if (handled.has(error)) return
    handled.add(error)
  }

  if (notifyIfOutage(error)) return

  clearSession()
  toast.error('Sesi telah berakhir', {
    description: 'Kamu akan diarahkan ke halaman login.',
    duration: 4000,
  })
  setTimeout(() => {
    if (window.location.pathname !== '/login') {
      window.location.href = '/login'
    }
  }, 1500)
}

export {
  API_BASE_URL,
  clearSession,
  getAccessToken,
  handleRefreshFailure,
  refreshAccessToken,
  refreshSession,
  setAccessToken,
}
