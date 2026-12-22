import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { menuSections } from '@/config/menuConfig'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appKey: 'LIBRARY',
    appTitle: 'Perpustakaan',
    appSubtitle: 'Sistem Informasi Perpustakaan Madrasah',
    logoAlt: 'Logo Perpustakaan MTs Persis 241 Al-Ikhlash',
    loginTitle: 'Masuk ke Perpustakaan',
    loginSubtitle:
      'Katalog koleksi, sirkulasi peminjaman, denda, dan bebas pustaka.',
    homeRoute: '/',
    ssoApp: 'library',
  },
  setup: (app) => provideAppShell(app, { name: 'Perpustakaan', menuSections }),
})
