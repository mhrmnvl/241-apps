import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { appShell } from '@/config/appShell'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appKey: 'PORTAL',
    appTitle: '241 Portal',
    appSubtitle: 'Portal & CMS Madrasah',
    logoAlt: 'Logo MTs Persis 241 Al-Ikhlash',
    loginTitle: 'Masuk ke 241 Portal',
    loginSubtitle: 'Pengelolaan konten dan profil publik madrasah.',
    homeRoute: '/dashboard',
    ssoApp: 'portal',
  },
  setup: (app) => provideAppShell(app, appShell),
})
