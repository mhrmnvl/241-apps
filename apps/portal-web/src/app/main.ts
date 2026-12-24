import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { appShell } from '@/config/appShell'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appSubtitle: 'Portal & CMS Madrasah',
    loginSubtitle: 'Pengelolaan konten dan profil publik madrasah.',
    homeRoute: '/dashboard',
    ssoApp: 'portal',
  },
  setup: (app) => provideAppShell(app, appShell),
})
