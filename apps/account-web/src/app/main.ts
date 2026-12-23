import '@/style.css'
import { mountApp } from '@mts241alikhlash/platform/app'
import router from '@/app/providers/router'

void mountApp({
  router,
  auth: {
    appKey: 'ACCOUNT',
    appTitle: '241 Akun',
    appSubtitle: 'Akun sekolah',
    logoAlt: 'Logo 241',
    loginTitle: 'Masuk ke 241 Akun',
    loginSubtitle: 'Satu akun untuk semua aplikasi madrasah.',
    homeRoute: '/',
    ssoApp: 'account',
  },
})
