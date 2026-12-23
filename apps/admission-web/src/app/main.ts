import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { ensureMyApplication } from '@/features/admission/auth/api/publicAuthApi'
import { installZodErrorMap } from '@/shared/zodErrorMap'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { appShell } from '@/config/appShell'
import router from '@/app/providers/router'

installZodErrorMap()

void mountApp({
  router,
  auth: {
    appKey: 'admission',
    appTitle: 'PSB MTs Persis 241',
    appSubtitle: 'Penerimaan Santri Baru',
    logoAlt: 'Logo MTs Persis 241 Al-Ikhlash',
    loginTitle: 'Masuk PSB',
    loginSubtitle: 'Masuk untuk melanjutkan pendaftaran atau mengelola PSB.',
    homeRoute: '/dashboard',
    ssoApp: 'admission',
    signUpUrl: '/register',
    ensureApplicantApplication: async () => {
      await ensureMyApplication()
    },
  },
  setup: (app) => provideAppShell(app, appShell),
})
