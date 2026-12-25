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
    appSubtitle: 'Penerimaan Siswa Baru',
    loginSubtitle: 'Masuk untuk melanjutkan pendaftaran atau mengelola PPDB.',
    homeRoute: '/dashboard',
    ssoApp: 'admission',
    signUpUrl: '/register',
    ensureApplicantApplication: async () => {
      await ensureMyApplication()
    },
  },
  setup: (app) => provideAppShell(app, appShell),
})
