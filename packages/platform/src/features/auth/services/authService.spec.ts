import { beforeEach, describe, expect, it, vi } from 'vitest'
import identityErrors from '@mts241alikhlash/web-shared/errors/identity.json'
import { addErrorSentences } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import type { AuthUser } from '../types'

vi.mock('../api/authApi', () => ({ authApi: { login: vi.fn() } }))

vi.mock('@mts241alikhlash/web-shared/utils/api', () => ({
  restoreSession: vi.fn(),
  setAccessToken: vi.fn(),
  clearSession: vi.fn(),
}))

vi.mock('./authSessionService', () => ({
  authSessionService: {
    persistUser: vi.fn(),
    hydrateUser: vi.fn(),
    clearPersistedSession: vi.fn(),
  },
}))

vi.mock('./authIdentityService', () => ({
  authIdentityService: { fetchIdentity: vi.fn() },
}))

const { restoreSession: mintTokenFromCookie, clearSession } =
  await import('@mts241alikhlash/web-shared/utils/api')
const { authSessionService } = await import('./authSessionService')
const { authIdentityService } = await import('./authIdentityService')
const { authService } = await import('./authService')
const { authApi } = await import('../api/authApi')

addErrorSentences(identityErrors)

const IDENTITY: AuthUser = {
  id: 'user-1',
  username: 'guru01',
  isActive: true,
  roles: ['TEACHER'],
  permissions: ['presence-records.read-own'],
  name: 'Ahmad',
}

describe('authService.restoreSession', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('reports no session when the cookie is absent or dead', async () => {
    vi.mocked(mintTokenFromCookie).mockResolvedValue(null)

    await expect(authService.restoreSession()).resolves.toBe(false)
    expect(authIdentityService.fetchIdentity).not.toHaveBeenCalled()
    expect(authSessionService.persistUser).not.toHaveBeenCalled()
  })

  it('trusts the identity this origin already holds, without refetching', async () => {
    vi.mocked(mintTokenFromCookie).mockResolvedValue({
      id: 'user-1',
      username: 'guru01',
      isActive: true,
    })
    vi.mocked(authSessionService.hydrateUser).mockReturnValue(IDENTITY)

    await expect(authService.restoreSession()).resolves.toBe(true)
    expect(authIdentityService.fetchIdentity).not.toHaveBeenCalled()
  })

  it('fetches and persists the identity on an origin that has none', async () => {
    vi.mocked(mintTokenFromCookie).mockResolvedValue({
      id: 'user-1',
      username: 'guru01',
      isActive: true,
    })
    vi.mocked(authSessionService.hydrateUser).mockReturnValue(null)
    vi.mocked(authIdentityService.fetchIdentity).mockResolvedValue(IDENTITY)

    await expect(authService.restoreSession()).resolves.toBe(true)
    expect(authSessionService.persistUser).toHaveBeenCalledWith(IDENTITY)
  })

  it('drops the token when the identity cannot be read', async () => {
    vi.mocked(mintTokenFromCookie).mockResolvedValue({
      id: 'user-1',
      username: 'guru01',
      isActive: true,
    })
    vi.mocked(authSessionService.hydrateUser).mockReturnValue(null)
    vi.mocked(authIdentityService.fetchIdentity).mockRejectedValue(
      new Error('network'),
    )

    await expect(authService.restoreSession()).resolves.toBe(false)
    expect(clearSession).toHaveBeenCalled()
    expect(authSessionService.persistUser).not.toHaveBeenCalled()
  })
})

describe('authService.loginUser', () => {
  it.each([
    [
      429,
      { code: 'ACCOUNT_LOCKED', data: { minutes: 15 } },
      'Terlalu banyak percobaan login. Coba lagi dalam 15 menit.',
    ],
    [401, { code: 'INVALID_CREDENTIALS' }, 'Username atau kata sandi salah.'],
    [403, { code: 'STAFF_USE_SCHOOL_LOGIN' }, 'Staf masuk lewat akun sekolah.'],
  ])('explains a %i refusal', async (status, body, sentence) => {
    vi.mocked(authApi.login).mockRejectedValue(
      new ServiceRequestError(status, body),
    )
    await expect(
      authService.loginUser({ login: 'guru', password: 'x' }),
    ).rejects.toThrow(sentence)
  })
})
