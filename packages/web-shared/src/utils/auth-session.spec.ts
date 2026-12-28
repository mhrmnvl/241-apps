import { toast } from 'vue-sonner'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import {
  clearSession,
  getAccessToken,
  handleRefreshFailure,
  refreshAccessToken,
  setAccessToken,
} from './auth-session'
import { ServiceRequestError } from './request-error'

vi.mock('vue-sonner', () => ({ toast: { error: vi.fn() } }))

const fetchMock = vi.fn()
const toastError = vi.mocked(toast.error)

const json = (status: number, body: unknown) =>
  new Response(JSON.stringify(body), {
    status,
    headers: { 'content-type': 'application/json' },
  })

beforeEach(() => {
  vi.clearAllMocks()
  fetchMock.mockReset()
  vi.stubGlobal('fetch', fetchMock)
  clearSession()
})

describe('refreshAccessToken', () => {
  it('shares one refresh between parallel callers', async () => {
    fetchMock.mockResolvedValue(json(200, { data: { accessToken: 'new' } }))

    const [a, b] = await Promise.all([
      refreshAccessToken(),
      refreshAccessToken(),
    ])

    expect(fetchMock).toHaveBeenCalledTimes(1)
    expect(a).toBe('new')
    expect(b).toBe('new')
  })

  it('stores the new token', async () => {
    fetchMock.mockResolvedValue(json(200, { accessToken: 'fresh' }))
    await refreshAccessToken()
    expect(getAccessToken()).toBe('fresh')
  })

  it('throws on failure and allows a later refresh', async () => {
    fetchMock.mockResolvedValueOnce(json(401, { message: 'expired' }))
    await expect(refreshAccessToken()).rejects.toBeInstanceOf(
      ServiceRequestError,
    )

    fetchMock.mockResolvedValueOnce(json(200, { accessToken: 'again' }))
    await expect(refreshAccessToken()).resolves.toBe('again')
  })
})

describe('handleRefreshFailure', () => {
  it('keeps the session and warns on an outage', () => {
    setAccessToken('keep')
    handleRefreshFailure({ response: { status: 503 } })

    expect(getAccessToken()).toBe('keep')
    expect(toastError).toHaveBeenCalledWith(
      'Layanan sedang tidak tersedia',
      expect.objectContaining({ duration: 6000 }),
    )
  })

  it('clears the session and announces expiry on a 401', () => {
    vi.useFakeTimers()
    setAccessToken('gone')
    handleRefreshFailure({ response: { status: 401 } })

    expect(getAccessToken()).toBeNull()
    expect(toastError).toHaveBeenCalledWith(
      'Sesi Anda telah berakhir. Silakan login kembali.',
      { duration: 4000 },
    )
    vi.useRealTimers()
  })

  it.each([
    ['/exams', '', '', '/login?redirect=%2Fexams'],
    [
      '/exams',
      '?page=2&status=OPEN',
      '#rooms',
      '/login?redirect=%2Fexams%3Fpage%3D2%26status%3DOPEN%23rooms',
    ],
    ['/oauth/callback', '?code=used', '', '/login'],
  ])('leaves %s%s%s for %s after 1500 ms', (pathname, search, hash, login) => {
    vi.useFakeTimers()
    const here = pathname + search + hash
    const location = { pathname, search, hash, href: here }
    vi.stubGlobal('window', {
      location,
      localStorage: { removeItem: vi.fn() },
    })

    handleRefreshFailure({ response: { status: 401 } })
    vi.advanceTimersByTime(1499)
    expect(location.href).toBe(here)
    vi.advanceTimersByTime(1)
    expect(location.href).toBe(login)

    vi.unstubAllGlobals()
    vi.useRealTimers()
  })

  it('does not redirect when already on /login', () => {
    vi.useFakeTimers()
    const location = { pathname: '/login', href: '/login?x=1' }
    vi.stubGlobal('window', {
      location,
      localStorage: { removeItem: vi.fn() },
    })

    handleRefreshFailure({ response: { status: 401 } })
    vi.advanceTimersByTime(2000)
    expect(location.href).toBe('/login?x=1')

    vi.unstubAllGlobals()
    vi.useRealTimers()
  })

  it('reports one error only once', () => {
    const failure = { response: { status: 401 } }
    handleRefreshFailure(failure)
    handleRefreshFailure(failure)
    expect(toastError).toHaveBeenCalledTimes(1)
  })
})
