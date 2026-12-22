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
import { appShell } from '@/config/appShell'

configureAuth({
  appKey: 'PORTAL',
  appTitle: '241 Portal',
  appSubtitle: 'Portal & CMS Madrasah',
  logoAlt: 'Logo MTs Persis 241 Al-Ikhlash',
  loginTitle: 'Masuk ke 241 Portal',
  loginSubtitle: 'Pengelolaan konten dan profil publik madrasah.',
  homeRoute: '/dashboard',
  ssoApp: 'portal',
})

void authService.restoreSession().finally(() => {
  const app = createApp(App as Component)
    .use(store)
    .use(VueQueryPlugin, { queryClient })

  app.config.errorHandler = (error) => console.error(error)

  provideAppShell(app, appShell)
  app.use(router).mount('#app')
})
