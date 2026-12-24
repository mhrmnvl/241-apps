import type { RouteRecordRaw } from 'vue-router'

export const documentTypeRoutes: RouteRecordRaw[] = [
  {
    path: '/admin/document-types',
    name: 'admin-document-types',
    component: () => import('./views/DocumentTypeListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admission-document-types.read',
      title: 'Jenis Berkas',
      breadcrumbs: [
        { title: 'Admin PPDB', href: '/admin' },
        { title: 'Jenis Berkas', href: '/admin/document-types' },
      ],
    },
  },
]
