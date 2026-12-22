import { createApp } from 'vue'
import type { Component } from 'vue'
import { VueQueryPlugin } from '@tanstack/vue-query'
import { authService, configureAuth } from '@mts241alikhlash/platform/auth'
import { configureProfile } from '@mts241alikhlash/platform/profile'
import { queryClient } from '@mts241alikhlash/platform/reference-data'
import '@/style.css'
import App from '@/app/App.vue'
import { schoolIdentityProvider } from '@/app/providers/profile/school-identity'
import router from '@/app/providers/router'
import store from '@/app/providers/store'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { menuSections } from '@/config/menuConfig'

configureAuth({
  appKey: 'ACADEMIC',
  appTitle: '241 Academic',
  appSubtitle: 'Sistem Informasi Akademik',
  logoAlt: 'Logo 241 Academic',
  loginTitle: 'Masuk ke 241 Academic',
  loginSubtitle:
    'Sistem informasi akademik, kurikulum, jadwal, dan kesiswaan madrasah.',
  homeRoute: '/academic/info',
  ssoApp: 'academic',
})

configureProfile({ schoolIdentityProvider })

void authService.restoreSession().finally(() => {
  const app = createApp(App as Component)
    .use(store)
    .use(VueQueryPlugin, { queryClient })

  app.config.errorHandler = (error) => console.error(error)

  provideAppShell(app, { name: '241 Academic', menuSections })
  app.use(router).mount('#app')
})
