import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { correspondenceMenuSections } from '@/config/menuConfig'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appSubtitle: 'Sistem Persuratan Madrasah',
    loginSubtitle: 'Pengelolaan surat keluar, surat masuk, dan disposisi.',
    homeRoute: '/',
    ssoApp: 'correspondence',
  },
  setup: (app) =>
    provideAppShell(app, {
      menuSections: correspondenceMenuSections,
    }),
})
