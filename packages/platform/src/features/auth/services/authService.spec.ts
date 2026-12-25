import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { toast } from 'vue-sonner'
import identityErrors from '@mts241alikhlash/web-shared/errors/identity.json'
import { addErrorSentences } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import type { AuthUser } from '../types'

vi.mock('vue-sonner', () => ({ toast: { error: vi.fn() } }))

vi.mock('../api/authApi', () => ({
  authApi: { login: vi.fn(), logout: vi.fn(), me: vi.fn() },
}))

vi.mock('@mts241alikhlash/web-shared/utils/auth-session', () => ({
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

vi.mock('../../profile/api/profileApi', () => ({
  profileApi: { getMyProfile: vi.fn() },
}))

const { restoreSession: mintTokenFromCookie, clearSession } =
  await import('@mts241alikhlash/web-shared/utils/auth-session')
const { authSessionService } = await import('./authSessionService')
const { authService } = await import('./authService')
const { authApi } = await import('../api/authApi')
const { profileApi } = await import('../../profile/api/profileApi')
const { useAuthStore } = await import('../stores/authStore')

addErrorSentences(identityErrors)

const IDENTITY: AuthUser = {
  id: 'user-1',
  username: 'guru01',
  isActive: true,
  roles: ['TEACHER'],
  permissions: ['presence-records.read-own'],
  name: 'Ahmad',
}

beforeEach(() => {
  vi.clearAllMocks()
  setActivePinia(createPinia())
})

describe('authService.restoreSession', () => {
  it('reports no session when the cookie is absent or dead', async () => {
    vi.mocked(mintTokenFromCookie).mockResolvedValue(null)

    await expect(authService.restoreSession()).resolves.toBe(false)
    expect(authApi.me).not.toHaveBeenCalled()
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
    expect(authApi.me).not.toHaveBeenCalled()
    expect(useAuthStore().user).toEqual(IDENTITY)
  })

  it('replaces the stored identity when the session belongs to someone else', async () => {
    vi.mocked(mintTokenFromCookie).mockResolvedValue({
      id: 'user-1',
      username: 'guru01',
      isActive: true,
    })
    vi.mocked(authSessionService.hydrateUser).mockReturnValue({
      ...IDENTITY,
      id: 'user-2',
      permissions: ['users.manage'],
    })
    vi.mocked(authApi.me).mockResolvedValue(IDENTITY)

    await expect(authService.restoreSession()).resolves.toBe(true)
    expect(authSessionService.persistUser).toHaveBeenCalledWith(IDENTITY)
    expect(useAuthStore().user).toEqual(IDENTITY)
  })

  it('fetches and persists the identity on an origin that has none', async () => {
    vi.mocked(mintTokenFromCookie).mockResolvedValue({
      id: 'user-1',
      username: 'guru01',
      isActive: true,
    })
    vi.mocked(authSessionService.hydrateUser).mockReturnValue(null)
    vi.mocked(authApi.me).mockResolvedValue(IDENTITY)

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
    vi.mocked(authApi.me).mockRejectedValue(new Error('network'))

    await expect(authService.restoreSession()).resolves.toBe(false)
    expect(clearSession).toHaveBeenCalled()
    expect(authSessionService.persistUser).not.toHaveBeenCalled()
  })
})

describe('authService.logoutUser', () => {
  beforeEach(() => {
    useAuthStore().setUser(IDENTITY)
  })

  it.each([
    ['the server ended the session', undefined],
    ['the session was already over', new ServiceRequestError(401, {})],
  ])('forgets the user when %s', async (_, refusal) => {
    if (refusal) vi.mocked(authApi.logout).mockRejectedValueOnce(refusal)

    await authService.logoutUser()

    expect(useAuthStore().user).toBeNull()
    expect(authSessionService.clearPersistedSession).toHaveBeenCalled()
    expect(toast.error).not.toHaveBeenCalled()
  })

  it('stays signed in and says so when the server was not reached', async () => {
    const failure = new ServiceRequestError(0, {}, 'ERR_NETWORK')
    vi.mocked(authApi.logout).mockRejectedValueOnce(failure)

    await expect(authService.logoutUser()).rejects.toBe(failure)

    expect(useAuthStore().user).toEqual(IDENTITY)
    expect(authSessionService.clearPersistedSession).not.toHaveBeenCalled()
    expect(toast.error).toHaveBeenCalledWith(
      'Gagal keluar. Anda masih masuk di perangkat ini. Periksa koneksi, lalu coba lagi.',
    )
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

describe('authService.syncAuthenticatedUserProfile', () => {
  it('adds the photo and the current name of the signed-in user', async () => {
    useAuthStore().setUser(IDENTITY)
    vi.mocked(profileApi.getMyProfile).mockResolvedValue({
      name: 'Ahmad Baru',
      avatarUrl: 'https://files.example/avatar.jpg',
    } as Awaited<ReturnType<typeof profileApi.getMyProfile>>)

    await authService.syncAuthenticatedUserProfile()

    const user = {
      ...IDENTITY,
      name: 'Ahmad Baru',
      avatarUrl: 'https://files.example/avatar.jpg',
    }
    expect(useAuthStore().user).toEqual(user)
    expect(authSessionService.persistUser).toHaveBeenCalledWith(user)
  })
})
