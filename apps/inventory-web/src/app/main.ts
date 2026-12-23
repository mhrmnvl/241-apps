import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { menuSections } from '@/config/menuConfig'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appKey: 'INVENTORY',
    appTitle: '241 Inventory',
    appSubtitle: 'Sistem Informasi Manajemen Aset',
    logoAlt: 'Logo 241 Inventory',
    loginTitle: 'Masuk ke 241 Inventory',
    loginSubtitle: 'Manajemen aset dan inventaris madrasah.',
    homeRoute: '/dashboard',
    ssoApp: 'inventory',
  },
  setup: (app) => provideAppShell(app, { name: '241 Inventory', menuSections }),
})
