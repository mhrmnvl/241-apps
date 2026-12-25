import { API_BASE_URL } from '@mts241alikhlash/web-shared/utils/auth-session'
import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { identityClient } from '../../../clients/identity'
import type {
  ChangePasswordPayload,
  LoginPayload,
  ResetPasswordPayload,
} from '../types'

export const authApi = {
  login: (body: LoginPayload) =>
    unwrap(identityClient.POST('/auth/login', { body })),

  googleStartUrl: (returnOrigin?: string, intent?: 'signin' | 'signup') => {
    const base = `${API_BASE_URL}/auth/google`
    if (!returnOrigin) return base
    const params = new URLSearchParams({ redirect: returnOrigin })
    if (intent === 'signup') params.set('intent', 'signup')
    return `${base}?${params.toString()}`
  },

  me: () => unwrap(identityClient.GET('/auth/me')),

  logout: () => unwrap(identityClient.POST('/auth/logout')),

  changePassword: (body: ChangePasswordPayload) =>
    unwrap(identityClient.POST('/auth/change-password', { body })),

  forgotPassword: (login: string) =>
    unwrap(identityClient.POST('/auth/forgot-password', { body: { login } })),

  resetPassword: (body: ResetPasswordPayload) =>
    unwrap(identityClient.POST('/auth/reset-password', { body })),
}
