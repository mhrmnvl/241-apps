import type { LocationQueryValue } from 'vue-router'
import { ssoService } from '@mts241alikhlash/platform/auth'
import { API_BASE_URL } from '@mts241alikhlash/web-shared/utils/auth-session'
import { identityClient } from '@/shared/api/clients'

type ContinueQuery = LocationQueryValue | LocationQueryValue[] | undefined

export function continueTarget(value: ContinueQuery): string | null {
  return typeof value === 'string' && value.startsWith('/sso/authorize?')
    ? value
    : null
}

const MESSAGES: Record<number, string> = {
  401: 'Nama pengguna atau kata sandi salah.',
  403: 'Akun pendaftar masuk lewat aplikasi PPDB.',
  429: 'Terlalu banyak percobaan. Coba lagi sebentar lagi.',
}

export const accountLoginService = {
  signIn: async (identifier: string, password: string): Promise<string> => {
    try {
      const { response } = await identityClient.POST('/sso/login', {
        body: { identifier, password },
      })
      if (response.ok) return 'ok'
      return MESSAGES[response.status] ?? 'Layanan masuk sedang tidak tersedia.'
    } catch {
      return 'Layanan masuk sedang tidak tersedia.'
    }
  },

  continueAfterSignIn: async (value: ContinueQuery): Promise<void> => {
    const target = continueTarget(value)
    if (target) {
      window.location.assign(`${API_BASE_URL}${target}`)
      return
    }
    await ssoService.startSignIn('/')
  },
}
