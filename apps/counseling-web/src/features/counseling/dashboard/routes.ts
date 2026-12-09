import type { RouteRecordRaw } from 'vue-router'

export const dashboardRoutes: RouteRecordRaw[] = [
  {
    path: '',
    name: 'counseling-dashboard',
    component: () => import('./views/DashboardView.vue'),
    meta: {
      title: 'Beranda · 241 BK & Kesantrian',
      requiresAuth: true,
      requiredPermission: 'counseling-dashboard.read',
      breadcrumbs: [{ title: 'Beranda' }],
    },
  },
]
