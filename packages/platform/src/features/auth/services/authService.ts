import {
  clearSession,
  restoreSession as mintTokenFromCookie,
  setAccessToken,
} from '@mts241alikhlash/web-shared/utils/auth-session'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { notifyIfOutage } from '@mts241alikhlash/web-shared/utils/notify-outage'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { toast } from 'vue-sonner'
import { profileApi } from '../../profile/api/profileApi'
import { useReferenceList } from '../../reference-data'
import { authApi } from '../api/authApi'
import { useAuthStore } from '../stores/authStore'
import type { LoginPayload } from '../types'
import { authSessionService } from './authSessionService'

async function loadUser() {
  const user = await authApi.me()
  authSessionService.persistUser(user)
  useAuthStore().setUser(user)
}

export const authService = {
  loginUser: async (payload: LoginPayload) => {
    try {
      const { accessToken } = await authApi.login(payload)
      setAccessToken(accessToken)
      await loadUser()
    } catch (error) {
      throw new Error(
        readServiceError(error, 'Login gagal. Silakan coba lagi.'),
        { cause: error },
      )
    }
  },

  restoreSession: async (): Promise<boolean> => {
    const refreshed = await mintTokenFromCookie()
    if (!refreshed) return false

    const stored = authSessionService.hydrateUser()
    if (stored?.id === refreshed.id) {
      useAuthStore().setUser(stored)
      return true
    }
    authSessionService.clearPersistedSession()

    try {
      await loadUser()
      return true
    } catch (err) {
      if (notifyIfOutage(err)) return false

      clearSession()
      return false
    }
  },

  logoutUser: async () => {
    try {
      await authApi.logout()
    } catch (error) {
      const alreadyOver =
        error instanceof ServiceRequestError && error.response.status === 401
      if (!alreadyOver) {
        toast.error(
          'Gagal keluar. Anda masih masuk di perangkat ini. Periksa koneksi, lalu coba lagi.',
        )
        throw error
      }
    }
    clearSession()
    authSessionService.clearPersistedSession()
    useAuthStore().clearUser()
    useReferenceList().clear()
  },

  syncAuthenticatedUserProfile: async () => {
    const store = useAuthStore()
    if (!store.user) return

    try {
      const { name, avatarUrl } = await profileApi.getMyProfile()
      const user = { ...store.user, name, avatarUrl }
      store.setUser(user)
      authSessionService.persistUser(user)
    } catch (err) {
      notifyIfOutage(err)
    }
  },
}
