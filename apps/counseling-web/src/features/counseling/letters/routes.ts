import type { RouteRecordRaw } from 'vue-router'

export const lettersRoutes: RouteRecordRaw[] = [
  {
    path: 'letters',
    name: 'counseling-letters',
    component: () => import('./views/LettersView.vue'),
    meta: {
      title: 'Surat Internal · 241 BK & Kesantrian',
      requiresAuth: true,
      requiredPermission: 'counseling-letters.read',
      breadcrumbs: [{ title: 'Surat Internal' }],
    },
  },
  {
    path: 'letters/create',
    name: 'counseling-letter-create',
    component: () => import('./views/LetterFormView.vue'),
    meta: {
      title: 'Buat Surat Internal · 241 BK & Kesantrian',
      requiresAuth: true,
      requiredPermission: 'counseling-letters.create',
      breadcrumbs: [
        { title: 'Surat Internal', href: '/letters' },
        { title: 'Buat Surat' },
      ],
    },
  },
  {
    path: 'letters/:id',
    name: 'counseling-letter-detail',
    component: () => import('./views/LetterDetailView.vue'),
    meta: {
      title: 'Detail Surat Internal · 241 BK & Kesantrian',
      requiresAuth: true,
      requiredPermission: 'counseling-letters.read',
      breadcrumbs: [
        { title: 'Surat Internal', href: '/letters' },
        { title: 'Detail Surat' },
      ],
    },
  },
  {
    path: 'letters/:id/edit',
    name: 'counseling-letter-edit',
    component: () => import('./views/LetterFormView.vue'),
    meta: {
      title: 'Ubah Draf Surat · 241 BK & Kesantrian',
      requiresAuth: true,
      requiredPermission: 'counseling-letters.update',
      breadcrumbs: [
        { title: 'Surat Internal', href: '/letters' },
        { title: 'Ubah Draf Surat' },
      ],
    },
  },
  {
    path: 'letters/:id/print',
    name: 'counseling-letter-print',
    component: () => import('./views/LetterPrintView.vue'),
    meta: {
      title: 'Cetak Surat Internal · 241 BK & Kesantrian',
      requiresAuth: true,
      requiredPermission: 'counseling-letters.read',
      breadcrumbs: [
        { title: 'Surat Internal', href: '/letters' },
        { title: 'Cetak Surat' },
      ],
    },
  },
]
