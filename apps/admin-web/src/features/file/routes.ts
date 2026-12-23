import type { RouteRecordRaw } from 'vue-router'

export const fileRoutes: RouteRecordRaw[] = [
  {
    path: '/documents',
    name: 'files',
    component: () => import('./views/FilesView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'files.read',
      title: 'Arsip Berkas',
      breadcrumbs: [{ title: 'Berkas & Dokumen', href: '/documents' }],
    },
  },
]
