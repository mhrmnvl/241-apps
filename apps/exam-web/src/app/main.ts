import { createApp } from 'vue'
import type { Component } from 'vue'
import { VueQueryPlugin } from '@tanstack/vue-query'
import { authService, configureAuth } from '@mts241alikhlash/platform/auth'
import { queryClient } from '@mts241alikhlash/platform/reference-data'
import { installPrintFont } from '@mts241alikhlash/web-shared/print/printFont'
import '@/style.css'
import App from '@/app/App.vue'
import router from '@/app/providers/router'
import store from '@/app/providers/store'

installPrintFont()

configureAuth({
  appKey: 'EXAM',
  appTitle: 'Istiqra',
  appSubtitle: 'Sistem Ujian Berbasis Komputer',
  logoAlt: 'Logo Istiqra',
  logoSrc: '/istiqra.webp',
  loginTitle: 'Masuk ke Istiqra',
  loginSubtitle: 'Masuk untuk melanjutkan ke ujian.',
  identifierLabel: 'ID Pengguna',
  homeRoute: '/',
  ssoApp: 'exam',
})

void authService.restoreSession().finally(() => {
  const app = createApp(App as Component)
    .use(store)
    .use(VueQueryPlugin, { queryClient })

  app.config.errorHandler = (error) => console.error(error)

  app.use(router).mount('#app')
})
