import type { RouteRecordRaw } from 'vue-router'

export const dashboardRoutes: RouteRecordRaw[] = [
  {
    path: '',
    name: 'library-dashboard',
    component: () => import('./views/DashboardView.vue'),
    meta: {
      title: 'Dasbor Perpustakaan',
      requiresAuth: true,
      requiredPermission: 'library-dashboards.read',
      breadcrumbs: [{ title: 'Dasbor' }],
    },
  },
]
