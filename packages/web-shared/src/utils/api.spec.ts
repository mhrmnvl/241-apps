import { beforeEach, describe, expect, it, vi } from 'vitest'
import { toast } from 'vue-sonner'
import api from './api'
import { clearSession, getAccessToken, setAccessToken } from './auth-session'
import { ServiceRequestError } from './request-error'

vi.mock('vue-sonner', () => ({ toast: { error: vi.fn() } }))

const calls: { url: string; auth?: string }[] = []
let alwaysUnauthorized = false
let retryStatus = 200

const json = (status: number, body: unknown) =>
  new Response(JSON.stringify(body), {
    status,
    headers: { 'content-type': 'application/json' },
  })

function mockFetch(input: string | URL | Request, init?: RequestInit) {
  const url = typeof input === 'string' ? input : input.toString()
  const headers = new Headers(init?.headers)
  const auth = headers.get('authorization') ?? undefined
  calls.push({ url, auth })

  if (url.endsWith('/auth/refresh')) {
    return Promise.resolve(json(200, { accessToken: 'new' }))
  }
  if (!alwaysUnauthorized && auth === 'Bearer new') {
    return Promise.resolve(
      json(retryStatus, retryStatus < 400 ? 'ok' : { message: 'invalid' }),
    )
  }
  return Promise.resolve(json(401, {}))
}

const refreshCalls = () => calls.filter((c) => c.url.endsWith('/auth/refresh'))

beforeEach(() => {
  calls.length = 0
  alwaysUnauthorized = false
  retryStatus = 200
  vi.mocked(toast.error).mockClear()
  vi.stubGlobal('fetch', vi.fn(mockFetch))
  clearSession()
  setAccessToken('old')
})

describe('api refresh interceptor', () => {
  it('refreshes once for parallel 401s and retries both', async () => {
    const [a, b] = await Promise.all([api.get('/a'), api.get('/b')])

    expect(a.data).toBe('ok')
    expect(b.data).toBe('ok')
    expect(refreshCalls()).toHaveLength(1)
    expect(
      calls.filter((c) => c.auth === 'Bearer new' && !c.url.includes('auth')),
    ).toHaveLength(2)
  })

  it('does not refresh for a 401 on an /auth/ url', async () => {
    await expect(api.get('/auth/login')).rejects.toBeInstanceOf(
      ServiceRequestError,
    )
    expect(refreshCalls()).toHaveLength(0)
  })

  it('refreshes an expired token so that signing out reaches the server', async () => {
    await expect(api.post('/auth/logout')).resolves.toMatchObject({
      status: 200,
    })
    expect(refreshCalls()).toHaveLength(1)
  })

  it('does not refresh again when the retry is also 401', async () => {
    alwaysUnauthorized = true
    await expect(api.get('/a')).rejects.toBeInstanceOf(ServiceRequestError)
    expect(refreshCalls()).toHaveLength(1)
  })

  it('passes a failed retry to the caller without ending the session', async () => {
    retryStatus = 422
    const error = await api.get('/a').catch((e: unknown) => e)

    expect(error).toBeInstanceOf(ServiceRequestError)
    expect((error as ServiceRequestError).response.status).toBe(422)
    expect(toast.error).not.toHaveBeenCalled()
    expect(getAccessToken()).toBe('new')
  })
})
