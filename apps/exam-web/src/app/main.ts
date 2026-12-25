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
    appSubtitle: 'Sistem Ujian Berbasis Komputer',
    logoSrc: '/istiqra.webp',
    loginSubtitle: 'Masuk untuk melanjutkan ke ujian.',
    homeRoute: '/',
    ssoApp: 'exam',
  },
  setup: (app) => provideAppShell(app, appShell),
})
