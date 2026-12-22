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
  appKey: 'FINANCE',
  appTitle: 'Keuangan',
  appSubtitle: 'Sistem Informasi Keuangan Madrasah',
  logoAlt: 'Logo Keuangan MTs Persis 241 Al-Ikhlash',
  loginTitle: 'Masuk ke Keuangan',
  loginSubtitle: 'Kas harian, pembukuan, dan laporan keuangan madrasah.',
  homeRoute: '/',
  ssoApp: 'finance',
})

void authService.restoreSession().finally(() => {
  const app = createApp(App as Component)
    .use(store)
    .use(VueQueryPlugin, { queryClient })

  app.config.errorHandler = (error) => console.error(error)

  provideAppShell(app, { name: 'Keuangan', menuSections })
  app.use(router).mount('#app')
})
