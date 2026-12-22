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
import { menuSections } from '@/config/menuConfig'

configureAuth({
  appKey: 'HR',
  appTitle: '241 HR',
  appSubtitle: 'Kepegawaian, Presensi & Penggajian',
  logoAlt: 'Logo 241 HR',
  loginTitle: 'Masuk ke 241 HR',
  loginSubtitle: 'Kepegawaian, presensi, dan penggajian madrasah.',
  homeRoute: '/dashboard',
  ssoApp: 'hr',
})

void authService.restoreSession().finally(() => {
  const app = createApp(App as Component)
    .use(store)
    .use(VueQueryPlugin, { queryClient })

  app.config.errorHandler = (error) => console.error(error)

  provideAppShell(app, { name: '241 HR', menuSections })
  app.use(router).mount('#app')
})
