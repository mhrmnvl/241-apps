import { createApp } from 'vue'
import type { Component } from 'vue'
import { VueQueryPlugin } from '@tanstack/vue-query'
import { authService, configureAuth } from '@mts241alikhlash/platform/auth'
import { queryClient } from '@mts241alikhlash/platform/reference-data'
import '@/style.css'
import App from '@/app/App.vue'
import router from '@/app/providers/router'
import store from '@/app/providers/store'

configureAuth({
  appKey: 'INVENTORY',
  appTitle: '241 Inventory',
  appSubtitle: 'Sistem Informasi Manajemen Aset',
  logoAlt: 'Logo 241 Inventory',
  loginTitle: 'Masuk ke 241 Inventory',
  loginSubtitle: 'Manajemen aset dan inventaris madrasah.',
  identifierLabel: 'Nama pengguna',
  homeRoute: '/dashboard',
  ssoApp: 'inventory',
})

void authService.restoreSession().finally(() => {
  const app = createApp(App as Component)
    .use(store)
    .use(VueQueryPlugin, { queryClient })

  app.config.errorHandler = (error) => console.error(error)

  app.use(router).mount('#app')
})
