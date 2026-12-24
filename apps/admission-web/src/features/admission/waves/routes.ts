import type { RouteRecordRaw } from 'vue-router'

export const waveRoutes: RouteRecordRaw[] = [
  {
    path: '/admin/waves',
    name: 'admin-waves',
    component: () => import('./views/WaveListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admission-waves.read',
      title: 'Gelombang Pendaftaran',
      breadcrumbs: [
        { title: 'Admin PPDB', href: '/admin' },
        { title: 'Gelombang', href: '/admin/waves' },
      ],
    },
  },
]
