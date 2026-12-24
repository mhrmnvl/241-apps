import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { menuSections } from '@/config/menuConfig'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appSubtitle: 'Sistem Informasi Perpustakaan Madrasah',
    loginSubtitle:
      'Katalog koleksi, sirkulasi peminjaman, denda, dan bebas pustaka.',
    homeRoute: '/',
    ssoApp: 'library',
  },
  setup: (app) => provideAppShell(app, { menuSections }),
})
