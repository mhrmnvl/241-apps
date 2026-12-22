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
  appKey: 'ACADEMIC',
  appTitle: '241 Assessment',
  appSubtitle: 'Penilaian, Rapor & Presensi Kelas',
  logoAlt: 'Logo 241 Assessment',
  loginTitle: 'Masuk ke 241 Assessment',
  loginSubtitle: 'Masuk untuk melanjutkan ke penilaian, rapor, dan presensi.',
  homeRoute: '/dashboard',
  ssoApp: 'assessment',
})

void authService.restoreSession().finally(() => {
  const app = createApp(App as Component)
    .use(store)
    .use(VueQueryPlugin, { queryClient })

  app.config.errorHandler = (error) => console.error(error)

  provideAppShell(app, appShell)
  app.use(router).mount('#app')
})
