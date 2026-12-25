import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { menuSections } from '@/config/menuConfig'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appSubtitle: 'Kepegawaian, Presensi & Penggajian',
    loginSubtitle: 'Kepegawaian, presensi, dan penggajian madrasah.',
    homeRoute: '/dashboard',
    ssoApp: 'employee',
  },
  setup: (app) => provideAppShell(app, { menuSections }),
})
