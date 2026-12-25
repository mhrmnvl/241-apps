import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { menuSections } from '@/config/menuConfig'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appKey: 'EMPLOYEE',
    appTitle: '241 Kepegawaian',
    appSubtitle: 'Kepegawaian, Presensi & Penggajian',
    logoAlt: 'Logo 241 Kepegawaian',
    loginTitle: 'Masuk ke 241 Kepegawaian',
    loginSubtitle: 'Kepegawaian, presensi, dan penggajian madrasah.',
    homeRoute: '/dashboard',
    ssoApp: 'employee',
  },
  setup: (app) =>
    provideAppShell(app, { name: '241 Kepegawaian', menuSections }),
})
