import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { configureProfile } from '@mts241alikhlash/platform/profile'
import { schoolIdentityProvider } from '@/app/providers/profile/school-identity'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { menuSections } from '@/config/menuConfig'
import router from '@/app/providers/router'

configureProfile({ schoolIdentityProvider })

void mountApp({
  router,
  auth: {
    appSubtitle: 'Sistem Informasi Akademik',
    loginSubtitle:
      'Sistem informasi akademik, kurikulum, jadwal, dan kesiswaan madrasah.',
    homeRoute: '/academic/info',
    ssoApp: 'academic',
  },
  setup: (app) => provideAppShell(app, { menuSections }),
})
