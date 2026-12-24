import type { RouteRecordRaw } from 'vue-router'

export const statsRoutes: RouteRecordRaw[] = [
  {
    path: '/admin',
    name: 'admin-stats',
    component: () => import('./views/AdmissionStatsView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admissions.read',
      title: 'Dashboard PPDB',
      breadcrumbs: [{ title: 'Admin PPDB', href: '/admin' }],
    },
  },
]
