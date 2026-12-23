import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { menuSections } from '@/config/menuConfig'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appKey: 'COUNSELING',
    appTitle: 'BK & Kesantrian',
    appSubtitle: 'Sistem Bimbingan Konseling & Kesantrian',
    logoAlt: 'Logo BK & Kesantrian MTs Persis 241 Al-Ikhlash',
    loginTitle: 'Masuk ke BK & Kesantrian',
    loginSubtitle:
      'Pengelolaan pelanggaran, konseling BK, surat internal, izin keluar-masuk, dan arsip kegiatan.',
    homeRoute: '/',
    ssoApp: 'counseling',
  },
  setup: (app) =>
    provideAppShell(app, { name: 'BK & Kesantrian', menuSections }),
})
