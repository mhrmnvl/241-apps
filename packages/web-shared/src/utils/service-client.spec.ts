import { beforeEach, describe, expect, it, vi } from 'vitest'
import createClient from 'openapi-fetch'
import { toast } from 'vue-sonner'
import { getAccessToken, setAccessToken } from './auth-session'
import {
  ServiceRequestError,
  createServiceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from './service-client'
import { readServiceError } from './error-reader'

vi.mock('vue-sonner', () => ({ toast: { error: vi.fn() } }))
vi.hoisted(() => vi.stubEnv('VITE_API_BASE_URL', 'http://api.test'))

const fetchMock = vi.fn()
const json = (status: number, body: unknown) =>
  new Response(JSON.stringify(body), {
    status,
    headers: { 'content-type': 'application/json' },
  })

function urlOf(input: string | URL | Request): string {
  if (typeof input === 'string') return input
  return input instanceof Request ? input.url : input.toString()
}

function authOf(input: string | URL | Request): string | null {
  return input instanceof Request ? input.headers.get('authorization') : null
}

function client() {
  return createServiceClient<any>((o) => createClient<any>(o)) as any
}

beforeEach(() => {
  fetchMock.mockReset()
  vi.mocked(toast.error).mockClear()
  vi.stubGlobal('fetch', fetchMock)
  setAccessToken('t1')
})

describe('createServiceClient', () => {
  it('sends bearer token and credentials', async () => {
    fetchMock.mockResolvedValueOnce(json(200, { data: 1 }))
    await client().GET('/x')
    const req = fetchMock.mock.calls[0][0] as Request
    expect(req.headers.get('authorization')).toBe('Bearer t1')
    expect(req.credentials).toBe('include')
  })

  it('refreshes once on 401 and retries with same body', async () => {
    setAccessToken('t1')
    const calls: { url: string; auth: string | null; body: string }[] = []
    fetchMock.mockImplementation(async (input: string | URL | Request) => {
      const url = urlOf(input)
      if (url.endsWith('/auth/refresh')) {
        return json(200, { accessToken: 't2' })
      }
      const req = input as Request
      calls.push({
        url,
        auth: req.headers.get('authorization'),
        body: await req.clone().text(),
      })
      return req.headers.get('authorization') === 'Bearer t2'
        ? json(200, { data: 'ok' })
        : json(401, {})
    })
    const res = await client().POST('/x', { body: { a: 1 } })
    expect(res.data).toEqual({ data: 'ok' })
    expect(calls).toHaveLength(2)
    expect(calls[1].auth).toBe('Bearer t2')
    expect(calls[1].body).toBe(calls[0].body)
  })

  it('does not refresh again on second 401', async () => {
    let refreshes = 0
    fetchMock.mockImplementation((input: string | URL | Request) => {
      if (urlOf(input).endsWith('/auth/refresh')) {
        refreshes++
        return Promise.resolve(json(200, { accessToken: 't2' }))
      }
      return Promise.resolve(json(401, {}))
    })
    const res = await client().GET('/x')
    expect(res.response.status).toBe(401)
    expect(refreshes).toBe(1)
  })

  it('retries FormData with full body and no manual content-type', async () => {
    const seen: { ct: string | null; body: string }[] = []
    fetchMock.mockImplementation(async (input: string | URL | Request) => {
      if (urlOf(input).endsWith('/auth/refresh')) {
        return json(200, { accessToken: 't2' })
      }
      const req = input as Request
      const text = await req.clone().text()
      seen.push({ ct: req.headers.get('content-type'), body: text })
      return req.headers.get('authorization') === 'Bearer t2'
        ? json(200, { data: 'ok' })
        : json(401, {})
    })
    const fd = new FormData()
    fd.append('f', 'hello')
    const res = await client().POST('/x', {
      body: fd,
      bodySerializer: (b: FormData) => b,
    })
    expect(res.data).toEqual({ data: 'ok' })
    expect(seen[1].body).toContain('hello')
    expect(seen[0].ct).toMatch(/^multipart\/form-data; boundary=/)
  })

  it('passes a network failure of the retry to the caller', async () => {
    fetchMock
      .mockResolvedValueOnce(json(401, {}))
      .mockResolvedValueOnce(json(200, { accessToken: 't2' }))
      .mockRejectedValueOnce(new TypeError('Failed to fetch'))
    const err: any = await unwrap(client().GET('/x')).catch((e: any) => e)
    expect(err).toBeInstanceOf(ServiceRequestError)
    expect(err.code).toBe('ERR_NETWORK')
    expect(toast.error).not.toHaveBeenCalled()
    expect(getAccessToken()).toBe('t2')
  })

  it('ends the session when the refresh fails', async () => {
    vi.useFakeTimers()
    fetchMock.mockImplementation(() => Promise.resolve(json(401, {})))
    const err: any = await unwrap(client().GET('/x')).catch((e: any) => e)
    expect(err).toBeInstanceOf(ServiceRequestError)
    expect(err.response.status).toBe(401)
    expect(getAccessToken()).toBeNull()
    expect(toast.error).toHaveBeenCalledWith(
      'Sesi Anda telah berakhir. Silakan login kembali.',
      expect.anything(),
    )
    vi.useRealTimers()
  })

  it('refreshes once for parallel 401s', async () => {
    let refreshes = 0
    let release: (() => void) | undefined
    fetchMock.mockImplementation((input: string | URL | Request) => {
      if (urlOf(input).endsWith('/auth/refresh')) {
        refreshes++
        return new Promise<Response>((resolve) => {
          release = () => {
            resolve(json(200, { accessToken: 't2' }))
          }
        })
      }
      return Promise.resolve(
        authOf(input) === 'Bearer t2'
          ? json(200, { data: urlOf(input) })
          : json(401, {}),
      )
    })
    const both = Promise.all([
      unwrap(client().GET('/a')),
      unwrap(client().GET('/b')),
    ])
    await vi.waitFor(() => {
      expect(refreshes).toBe(1)
    })
    await new Promise((resolve) => setTimeout(resolve, 0))
    release?.()
    expect(await both).toEqual(['http://api.test/a', 'http://api.test/b'])
    expect(refreshes).toBe(1)
  })

  it('refreshes an expired token so that signing out reaches the server', async () => {
    fetchMock.mockImplementation((input: string | URL | Request) =>
      Promise.resolve(
        urlOf(input).endsWith('/auth/refresh')
          ? json(200, { accessToken: 't2' })
          : json(authOf(input) === 'Bearer t2' ? 200 : 401, { data: 'bye' }),
      ),
    )
    expect(await unwrap(client().POST('/auth/logout'))).toBe('bye')
  })

  it.each(['/auth/login', '/auth/refresh', '/sso/login', '/sso/exchange'])(
    'never refreshes for %s',
    async (path) => {
      fetchMock.mockResolvedValueOnce(json(401, {}))
      const res = await client().POST(path)
      expect(res.response.status).toBe(401)
      expect(fetchMock).toHaveBeenCalledTimes(1)
    },
  )
})

describe('unwrap', () => {
  it('returns undefined for 204', async () => {
    fetchMock.mockResolvedValueOnce(new Response(null, { status: 204 }))
    expect(await unwrap(client().DELETE('/x'))).toBeUndefined()
  })

  it('returns data.data', async () => {
    fetchMock.mockResolvedValueOnce(json(200, { data: { id: 1 } }))
    expect(await unwrap(client().GET('/x'))).toEqual({ id: 1 })
  })

  it('throws ServiceRequestError with server message', async () => {
    fetchMock.mockResolvedValueOnce(
      json(422, { code: 'PRESET_LOCKED', message: 'x' }),
    )
    const err: any = await unwrap(client().GET('/x')).catch((e: any) => e)
    expect(err).toBeInstanceOf(ServiceRequestError)
    expect(err.code).toBe('PRESET_LOCKED')
    expect(err.response.status).toBe(422)
    expect(readServiceError(err, 'f')).toBe('x')
  })

  it('never shows a plain-text answer', async () => {
    fetchMock.mockResolvedValueOnce(
      new Response('Failed to deserialize the JSON body', { status: 422 }),
    )
    const err: any = await unwrap(client().GET('/x')).catch((e: any) => e)
    expect(readServiceError(err, 'f')).toBe(
      'Data yang dikirim tidak dapat diproses. Periksa kembali isian Anda.',
    )
  })

  it('maps network TypeError to ERR_NETWORK', async () => {
    fetchMock.mockRejectedValueOnce(new TypeError('Failed to fetch'))
    const err: any = await unwrap(client().GET('/x')).catch((e: any) => e)
    expect(err).toBeInstanceOf(ServiceRequestError)
    expect(err.code).toBe('ERR_NETWORK')
    expect(readServiceError(err, 'f')).toMatch(/tidak/i)
  })
})

describe('unwrapPage', () => {
  it('fills missing meta fields with defaults', async () => {
    fetchMock.mockResolvedValueOnce(
      json(200, { data: [1], meta: { total: 5 } }),
    )
    expect(await unwrapPage(client().GET('/x'))).toEqual({
      data: [1],
      meta: { total: 5, page: 1, limit: 0 },
    })
  })

  it('defaults the whole meta when absent', async () => {
    fetchMock.mockResolvedValueOnce(json(200, {}))
    expect(await unwrapPage(client().GET('/x'))).toEqual({
      data: [],
      meta: { total: 0, page: 1, limit: 0 },
    })
  })
})

describe('unwrapBlob', () => {
  it('reads failure body as JSON error', async () => {
    fetchMock.mockResolvedValueOnce(json(403, { message: 'nope' }))
    const err: any = await unwrapBlob(
      client().GET('/x', { parseAs: 'blob' }),
    ).catch((e: any) => e)
    expect(err).toBeInstanceOf(ServiceRequestError)
    expect(err.response.data.message).toBe('nope')
  })

  it('returns blob', async () => {
    fetchMock.mockResolvedValueOnce(new Response('abc', { status: 200 }))
    const b = await unwrapBlob(client().GET('/x', { parseAs: 'blob' }))
    expect(await b.text()).toBe('abc')
  })
})
