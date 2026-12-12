import type { RouteRecordRaw } from 'vue-router'

export const statsRoutes: RouteRecordRaw[] = [
  {
    path: '/admin',
    name: 'admin-dashboard',
    component: () => import('./views/AdmissionStatsView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admissions.read',
      title: 'Dashboard PSB',
      breadcrumbs: [{ title: 'Admin PSB', href: '/admin' }],
    },
  },
]
