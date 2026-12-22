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
  appKey: 'COUNSELING',
  appTitle: 'BK & Kesantrian',
  appSubtitle: 'Sistem Bimbingan Konseling & Kesantrian',
  logoAlt: 'Logo BK & Kesantrian MTs Persis 241 Al-Ikhlash',
  loginTitle: 'Masuk ke BK & Kesantrian',
  loginSubtitle:
    'Pengelolaan pelanggaran, konseling BK, surat internal, izin keluar-masuk, dan arsip kegiatan.',
  homeRoute: '/',
  ssoApp: 'counseling',
})

void authService.restoreSession().finally(() => {
  const app = createApp(App as Component)
    .use(store)
    .use(VueQueryPlugin, { queryClient })

  app.config.errorHandler = (error) => console.error(error)

  provideAppShell(app, { name: 'BK & Kesantrian', menuSections })
  app.use(router).mount('#app')
})
