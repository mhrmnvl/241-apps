import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { menuSections } from '@/config/menuConfig'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appKey: 'ADMIN',
    appTitle: '241 Console',
    appSubtitle: 'Administrasi Platform Madrasah',
    logoAlt: 'Logo 241 Console',
    loginTitle: 'Masuk ke 241 Console',
    loginSubtitle: 'Administrasi platform madrasah.',
    homeRoute: '/dashboard',
    ssoApp: 'admin',
  },
  setup: (app) => provideAppShell(app, { name: '241 Console', menuSections }),
})
