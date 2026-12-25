import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { menuSections } from '@/config/menuConfig'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appSubtitle: 'Sistem Bimbingan Konseling & Kesantrian',
    loginSubtitle:
      'Pengelolaan pelanggaran, konseling BK, surat internal, izin keluar-masuk, dan arsip kegiatan.',
    homeRoute: '/',
    ssoApp: 'counseling',
  },
  setup: (app) => provideAppShell(app, { menuSections }),
})
