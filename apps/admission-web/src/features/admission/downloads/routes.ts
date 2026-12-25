import type { RouteRecordRaw } from 'vue-router'

export const downloadRoutes: RouteRecordRaw[] = [
  {
    path: '/admin/downloads',
    name: 'admin-downloads',
    component: () => import('./views/DownloadListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admission-downloads.read',
      title: 'Berkas Unduhan',
      breadcrumbs: [
        { title: 'Admin PPDB', href: '/admin' },
        { title: 'Berkas Unduhan', href: '/admin/downloads' },
      ],
    },
  },
]
