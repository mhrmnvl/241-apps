import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { menuSections } from '@/config/menuConfig'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appSubtitle: 'Sistem Informasi Keuangan Madrasah',
    loginSubtitle: 'Kas harian, pembukuan, dan laporan keuangan madrasah.',
    homeRoute: '/',
    ssoApp: 'finance',
  },
  setup: (app) => provideAppShell(app, { menuSections }),
})
