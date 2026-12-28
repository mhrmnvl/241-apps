import type { LocationQuery } from 'vue-router'
import { signInTarget, ssoService } from '@mts241alikhlash/platform/auth'
import { API_BASE_URL } from '@mts241alikhlash/web-shared/utils/auth-session'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { identityClient } from '@/shared/api/clients'

export function continueTarget(
  value: LocationQuery[string] | undefined,
): string | null {
  return typeof value === 'string' && value.startsWith('/sso/authorize?')
    ? value
    : null
}

export const accountLoginService = {
  signIn: async (login: string, password: string): Promise<string> => {
    try {
      await unwrap(
        identityClient.POST('/sso/login', { body: { login, password } }),
      )
      return 'ok'
    } catch (error) {
      return readServiceError(error, 'Layanan masuk sedang tidak tersedia.')
    }
  },

  continueAfterSignIn: async (query: LocationQuery): Promise<void> => {
    const target = continueTarget(query.continue)
    if (target) {
      window.location.assign(`${API_BASE_URL}${target}`)
      return
    }
    await ssoService.startSignIn(signInTarget(query))
  },
}
