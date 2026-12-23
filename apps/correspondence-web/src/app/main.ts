import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { correspondenceMenuSections } from '@/config/menuConfig'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appKey: 'CORRESPONDENCE',
    appTitle: '241 Persuratan',
    appSubtitle: 'Sistem Persuratan Madrasah',
    logoAlt: 'Logo 241 Persuratan',
    loginTitle: 'Masuk ke 241 Persuratan',
    loginSubtitle: 'Pengelolaan surat keluar, surat masuk, dan disposisi.',
    homeRoute: '/',
    ssoApp: 'correspondence',
  },
  setup: (app) =>
    provideAppShell(app, {
      name: '241 Persuratan',
      menuSections: correspondenceMenuSections,
    }),
})
