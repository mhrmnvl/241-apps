import type { RouteRecordRaw } from 'vue-router'

export const lateDocumentRoutes: RouteRecordRaw[] = [
  {
    path: '/admin/late-documents',
    name: 'admin-late-documents',
    component: () => import('./views/LateDocumentListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admission-late-documents.read',
      title: 'Berkas Susulan',
      description: 'Pantau dan periksa berkas yang menyusul setelah mendaftar.',
      breadcrumbs: [{ title: 'Berkas Susulan' }],
    },
  },
]
