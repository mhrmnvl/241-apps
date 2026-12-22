import { createApp } from 'vue'
import type { Component } from 'vue'
import { VueQueryPlugin } from '@tanstack/vue-query'
import { authService, configureAuth } from '@mts241alikhlash/platform/auth'
import { queryClient } from '@mts241alikhlash/platform/reference-data'
import '@/style.css'
import App from '@/app/App.vue'
import router from '@/app/providers/router'
import store from '@/app/providers/store'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { correspondenceMenuSections } from '@/config/menuConfig'

configureAuth({
  appKey: 'CORRESPONDENCE',
  appTitle: '241 Persuratan',
  appSubtitle: 'Sistem Persuratan Madrasah',
  logoAlt: 'Logo 241 Persuratan',
  loginTitle: 'Masuk ke 241 Persuratan',
  loginSubtitle: 'Pengelolaan surat keluar, surat masuk, dan disposisi.',
  homeRoute: '/',
  ssoApp: 'correspondence',
})

void authService.restoreSession().finally(() => {
  const app = createApp(App as Component)
    .use(store)
    .use(VueQueryPlugin, { queryClient })

  app.config.errorHandler = (error) => console.error(error)

  provideAppShell(app, {
    name: '241 Persuratan',
    menuSections: correspondenceMenuSections,
  })
  app.use(router).mount('#app')
})
