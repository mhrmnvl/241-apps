import '../style.css'
import { authService, configureAuth } from '@mts241alikhlash/platform/auth'
import { queryClient } from '@mts241alikhlash/platform/reference-data'
import { VueQueryPlugin } from '@tanstack/vue-query'
import { createApp } from 'vue'
import type { Component } from 'vue'
import { ensureMyApplication } from '@/features/admission/auth/api/publicAuthApi'
import { installZodErrorMap } from '@/shared/zodErrorMap'
import App from './App.vue'
import router from './providers/router'
import store from './providers/store'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { appShell } from '@/config/appShell'

installZodErrorMap()

configureAuth({
  appKey: 'admission',
  appTitle: 'PSB MTs Persis 241',
  appSubtitle: 'Penerimaan Santri Baru',
  logoAlt: 'Logo MTs Persis 241 Al-Ikhlash',
  loginTitle: 'Masuk PSB',
  loginSubtitle: 'Masuk untuk melanjutkan pendaftaran atau mengelola PSB.',
  homeRoute: '/dashboard',
  ssoApp: 'admission',
  signUpUrl: '/register',
  ensureApplicantApplication: async () => {
    await ensureMyApplication()
  },
})

void authService.restoreSession().finally(() => {
  const app = createApp(App as Component)
  app.config.errorHandler = (error) => console.error(error)
  provideAppShell(app, appShell)
  app.use(store).use(VueQueryPlugin, { queryClient }).use(router).mount('#app')
})
