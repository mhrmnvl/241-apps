import type { RouteRecordRaw } from 'vue-router'

export const homeroomRoutes: RouteRecordRaw[] = [
  {
    path: '/class-teacher/ledger',
    name: 'homeroom-legger',
    component: () => import('./views/LeggerView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'homeroom-records.read',
      title: 'Legger',
      breadcrumbs: [{ title: 'Wali Kelas', href: '#' }, { title: 'Legger' }],
    },
  },
  {
    path: '/class-teacher/report-data',
    name: 'homeroom-rapor-data',
    component: () => import('./views/HomeroomDataView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'homeroom-records.read',
      title: 'Data Rapor',
      breadcrumbs: [
        { title: 'Wali Kelas', href: '#' },
        { title: 'Data Rapor' },
      ],
    },
  },
]
