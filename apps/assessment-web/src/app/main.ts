import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { appShell } from '@/config/appShell'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appKey: 'ACADEMIC',
    appTitle: '241 Assessment',
    appSubtitle: 'Penilaian, Rapor & Presensi Kelas',
    logoAlt: 'Logo 241 Assessment',
    loginTitle: 'Masuk ke 241 Assessment',
    loginSubtitle: 'Masuk untuk melanjutkan ke penilaian, rapor, dan presensi.',
    homeRoute: '/dashboard',
    ssoApp: 'assessment',
  },
  setup: (app) => provideAppShell(app, appShell),
})
