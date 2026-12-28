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
  signInTarget: ({ redirect }: { redirect?: string }) => redirect ?? '/',
  ssoService: {
    startSignIn: (...args: unknown[]) => startSignInMock(...args),
  },
}))

import identityErrors from '@mts241alikhlash/web-shared/errors/identity.json'
import { addErrorSentences } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { accountLoginService, continueTarget } from './accountLoginService'

addErrorSentences(identityErrors)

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

  it.each([
    [401, { code: 'INVALID_CREDENTIALS' }, 'Username atau kata sandi salah.'],
    [
      403,
      { code: 'APPLICANTS_USE_ADMISSION_LOGIN' },
      'Akun pendaftar masuk lewat aplikasi PPDB.',
    ],
    [
      429,
      { code: 'ACCOUNT_LOCKED', data: { minutes: 15 } },
      'Terlalu banyak percobaan login. Coba lagi dalam 15 menit.',
    ],
    [
      429,
      { code: 'TOO_MANY_REQUESTS' },
      'Terlalu banyak percobaan. Coba lagi sebentar lagi.',
    ],
  ])('explains a %i refusal', async (status, error, sentence) => {
    postMock.mockResolvedValueOnce({
      response: new Response(null, { status }),
      error,
    })
    expect(await accountLoginService.signIn('admin', 'secret')).toBe(sentence)
  })

  it('says the server cannot be reached when the network is down', async () => {
    postMock.mockRejectedValueOnce(new TypeError('network down'))
    expect(await accountLoginService.signIn('admin', 'secret')).toBe(
      'Tidak dapat terhubung ke server. Periksa koneksi internet Anda.',
    )
  })

  it('redirects to continueTarget when valid, or starts SSO sign-in otherwise', async () => {
    const assignMock = vi.fn()
    vi.spyOn(window, 'location', 'get').mockReturnValue({
      ...window.location,
      assign: assignMock,
    })

    await accountLoginService.continueAfterSignIn({
      continue: '/sso/authorize?app=library',
    })
    expect(assignMock).toHaveBeenCalledWith('/sso/authorize?app=library')
    expect(startSignInMock).not.toHaveBeenCalled()

    await accountLoginService.continueAfterSignIn({
      continue: 'https://evil.example',
    })
    expect(startSignInMock).toHaveBeenCalledWith('/')

    await accountLoginService.continueAfterSignIn({ redirect: '/profile/edit' })
    expect(startSignInMock).toHaveBeenLastCalledWith('/profile/edit')
  })
})
