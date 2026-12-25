import {
  clearSession,
  restoreSession as mintTokenFromCookie,
  setAccessToken,
} from '@mts241alikhlash/web-shared/utils/api'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { notifyIfOutage } from '@mts241alikhlash/web-shared/utils/notify-outage'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { toast } from 'vue-sonner'
import { useReferenceList } from '../../reference-data'
import { authApi } from '../api/authApi'
import { useAuthStore } from '../stores/authStore'
import type { LoginPayload } from '../types'
import { authIdentityService } from './authIdentityService'
import { authProfileService } from './authProfileService'
import { authSessionService } from './authSessionService'

export const authService = {
  loginUser: async (payload: LoginPayload) => {
    try {
      const response = await authApi.login(payload)
      const data = response.data?.data

      if (!data?.accessToken) {
        throw new Error('Login gagal. Silakan coba lagi.')
      }

      setAccessToken(data.accessToken)
      const user = await authIdentityService.fetchIdentity()
      authSessionService.persistUser(user)

      const store = useAuthStore()
      store.setUser(user)

      return { ...data, user }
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
      const user = await authIdentityService.fetchIdentity()
      authSessionService.persistUser(user)
      useAuthStore().setUser(user)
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
    if (!store.user) return null

    const enrichedUser = await authProfileService.enrichUserWithProfile(
      store.user,
    )
    store.setUser(enrichedUser)
    authSessionService.persistUser(enrichedUser)

    return enrichedUser
  },
}
