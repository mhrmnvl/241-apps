import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appSubtitle: 'Akun sekolah',
    loginSubtitle: 'Satu akun untuk semua aplikasi madrasah.',
    homeRoute: '/',
    ssoApp: 'account',
  },
})
