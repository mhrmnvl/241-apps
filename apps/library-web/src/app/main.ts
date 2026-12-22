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
  appKey: 'LIBRARY',
  appTitle: 'Perpustakaan',
  appSubtitle: 'Sistem Informasi Perpustakaan Madrasah',
  logoAlt: 'Logo Perpustakaan MTs Persis 241 Al-Ikhlash',
  loginTitle: 'Masuk ke Perpustakaan',
  loginSubtitle:
    'Katalog koleksi, sirkulasi peminjaman, denda, dan bebas pustaka.',
  homeRoute: '/',
  ssoApp: 'library',
})

void authService.restoreSession().finally(() => {
  const app = createApp(App as Component)
    .use(store)
    .use(VueQueryPlugin, { queryClient })

  app.config.errorHandler = (error) => console.error(error)

  provideAppShell(app, { name: 'Perpustakaan', menuSections })
  app.use(router).mount('#app')
})
