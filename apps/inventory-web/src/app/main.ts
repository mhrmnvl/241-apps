import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { menuSections } from '@/config/menuConfig'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appSubtitle: 'Sistem Informasi Manajemen Aset',
    loginSubtitle: 'Manajemen aset dan inventaris madrasah.',
    homeRoute: '/dashboard',
    ssoApp: 'inventory',
  },
  setup: (app) => provideAppShell(app, { menuSections }),
})
