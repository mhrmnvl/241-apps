// @vitest-environment happy-dom
import { afterEach, describe, expect, it, vi } from 'vitest'

const postMock = vi.fn()
const startSignInMock = vi.fn()

vi.mock('@/shared/api/clients', () => ({
  identityClient: {
    POST: (...args: unknown[]) => postMock(...args),
  },
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  ssoService: {
    startSignIn: (...args: unknown[]) => startSignInMock(...args),
  },
}))

import { accountLoginService, continueTarget } from './accountLoginService'

describe('accountLoginService', () => {
  afterEach(() => {
    vi.clearAllMocks()
    vi.restoreAllMocks()
  })

  it('accepts only /sso/authorize? continue targets', () => {
    expect(continueTarget('/sso/authorize?app=library&state=abc')).toBe(
      '/sso/authorize?app=library&state=abc',
    )
    expect(
      continueTarget('https://evil.example/sso/authorize?app=x'),
    ).toBeNull()
    expect(continueTarget('/sso/login')).toBeNull()
    expect(continueTarget(['/sso/authorize?app=library'])).toBeNull()
    expect(continueTarget(undefined)).toBeNull()
  })

  it('returns ok on 204 response from /sso/login', async () => {
    postMock.mockResolvedValueOnce({
      response: new Response(null, { status: 204 }),
    })

    const result = await accountLoginService.signIn('admin', 'secret')
    expect(result).toBe('ok')
    expect(postMock).toHaveBeenCalledWith('/sso/login', {
      body: { login: 'admin', password: 'secret' },
    })
  })

  it('maps 401, 403, 429, and network failures to Indonesian messages', async () => {
    postMock.mockResolvedValueOnce({
      response: new Response(null, { status: 401 }),
    })
    expect(await accountLoginService.signIn('admin', 'wrong')).toBe(
      'Nama pengguna atau kata sandi salah.',
    )

    postMock.mockResolvedValueOnce({
      response: new Response(null, { status: 403 }),
    })
    expect(await accountLoginService.signIn('ppdb', 'secret')).toBe(
      'Akun pendaftar masuk lewat aplikasi PPDB.',
    )

    postMock.mockResolvedValueOnce({
      response: new Response(null, { status: 429 }),
    })
    expect(await accountLoginService.signIn('admin', 'secret')).toBe(
      'Terlalu banyak percobaan. Coba lagi sebentar lagi.',
    )

    const message = 'Terlalu banyak percobaan login. Coba lagi dalam 15 menit.'
    postMock.mockResolvedValueOnce({
      response: new Response(null, { status: 429 }),
      error: { code: 'ACCOUNT_LOCKED', message },
    })
    expect(await accountLoginService.signIn('admin', 'secret')).toBe(message)

    postMock.mockRejectedValueOnce(new TypeError('network down'))
    expect(await accountLoginService.signIn('admin', 'secret')).toBe(
      'Layanan masuk sedang tidak tersedia.',
    )
  })

  it('redirects to continueTarget when valid, or starts SSO sign-in otherwise', async () => {
    const assignMock = vi.fn()
    vi.spyOn(window, 'location', 'get').mockReturnValue({
      ...window.location,
      assign: assignMock,
    })

    await accountLoginService.continueAfterSignIn('/sso/authorize?app=library')
    expect(assignMock).toHaveBeenCalledWith('/sso/authorize?app=library')
    expect(startSignInMock).not.toHaveBeenCalled()

    await accountLoginService.continueAfterSignIn('https://evil.example')
    expect(startSignInMock).toHaveBeenCalledWith('/')
  })
})
