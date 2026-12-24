import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { menuSections } from '@/config/menuConfig'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appSubtitle: 'Administrasi Platform Madrasah',
    loginSubtitle: 'Administrasi platform madrasah.',
    homeRoute: '/dashboard',
    ssoApp: 'admin',
  },
  setup: (app) => provideAppShell(app, { menuSections }),
})
