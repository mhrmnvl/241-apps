import type { RouteRecordRaw } from 'vue-router'

export const raporRoutes: RouteRecordRaw[] = [
  {
    path: '/my/report-card',
    name: 'my-rapor',
    component: () => import('./views/MyRaporView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'report-cards.read-own',
      title: 'Rapor Saya',
      breadcrumbs: [{ title: 'Akademik Saya', href: '#' }, { title: 'Rapor' }],
    },
  },
  {
    path: '/report-card',
    name: 'rapor',
    component: () => import('./views/RaporView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'report-cards.read',
      title: 'Rapor Siswa',
      breadcrumbs: [{ title: 'Rapor', href: '#' }, { title: 'Rapor Siswa' }],
    },
  },
  {
    path: '/report-card/print',
    name: 'rapor-print',
    component: () => import('./views/PrintRaporView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'homeroom-records.read',
      title: 'Cetak Rapor',
      breadcrumbs: [{ title: 'Rapor', href: '#' }, { title: 'Cetak Rapor' }],
    },
  },
]
