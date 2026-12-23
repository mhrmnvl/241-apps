import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { menuSections } from '@/config/menuConfig'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appKey: 'HR',
    appTitle: '241 HR',
    appSubtitle: 'Kepegawaian, Presensi & Penggajian',
    logoAlt: 'Logo 241 HR',
    loginTitle: 'Masuk ke 241 HR',
    loginSubtitle: 'Kepegawaian, presensi, dan penggajian madrasah.',
    homeRoute: '/dashboard',
    ssoApp: 'hr',
  },
  setup: (app) => provideAppShell(app, { name: '241 HR', menuSections }),
})
