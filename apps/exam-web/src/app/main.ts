import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { installPrintFont } from '@mts241alikhlash/web-shared/print/printFont'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { appShell } from '@/config/appShell'
import router from '@/app/providers/router'

installPrintFont()

void mountApp({
  router,
  auth: {
    appKey: 'EXAM',
    appTitle: 'Istiqra',
    appSubtitle: 'Sistem Ujian Berbasis Komputer',
    logoAlt: 'Logo Istiqra',
    logoSrc: '/istiqra.webp',
    loginTitle: 'Masuk ke Istiqra',
    loginSubtitle: 'Masuk untuk melanjutkan ke ujian.',
    homeRoute: '/',
    ssoApp: 'exam',
  },
  setup: (app) => provideAppShell(app, appShell),
})
