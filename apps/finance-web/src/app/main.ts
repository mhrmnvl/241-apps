import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { menuSections } from '@/config/menuConfig'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appKey: 'FINANCE',
    appTitle: 'Keuangan',
    appSubtitle: 'Sistem Informasi Keuangan Madrasah',
    logoAlt: 'Logo Keuangan MTs Persis 241 Al-Ikhlash',
    loginTitle: 'Masuk ke Keuangan',
    loginSubtitle: 'Kas harian, pembukuan, dan laporan keuangan madrasah.',
    homeRoute: '/',
    ssoApp: 'finance',
  },
  setup: (app) => provideAppShell(app, { name: 'Keuangan', menuSections }),
})
