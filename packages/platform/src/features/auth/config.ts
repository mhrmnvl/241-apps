import { APP_NAMES } from '@mts241alikhlash/web-shared/constants/app-names'
import type { AppKey } from '@mts241alikhlash/web-shared/constants/app-names'
import { ref } from 'vue'

interface AuthConfig {
  appTitle: string
  appSubtitle: string
  logoAlt: string
  logoSrc: string
  loginTitle: string
  loginSubtitle: string
  usernameLabel: string
  homeRoute: string
  ssoApp: AppKey
  signUpUrl: string | null
  signUpLabel: string
  ensureApplicantApplication: () => Promise<unknown>
}

function namesOf(app: AppKey) {
  const name = APP_NAMES[app]
  return {
    appTitle: name,
    logoAlt: `Logo ${name}`,
    loginTitle: `Masuk ke ${name}`,
  }
}

export const authConfig = ref<AuthConfig>({
  ...namesOf('account'),
  appSubtitle: 'Akun sekolah',
  logoSrc: '/logo.webp',
  loginSubtitle: 'Masukkan kredensial Anda untuk melanjutkan',
  usernameLabel: 'Username atau email',
  homeRoute: '/',
  ssoApp: 'account',
  signUpUrl: null,
  signUpLabel: 'Belum punya akun?',
  ensureApplicantApplication: () => Promise.resolve(null),
})

export function configureAuth(config: Partial<typeof authConfig.value>) {
  authConfig.value = {
    ...authConfig.value,
    ...(config.ssoApp && namesOf(config.ssoApp)),
    ...config,
  }
}
