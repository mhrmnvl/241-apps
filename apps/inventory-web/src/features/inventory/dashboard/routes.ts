import type { RouteRecordRaw } from 'vue-router'

export const dashboardRoutes: RouteRecordRaw[] = [
  {
    path: '',
    redirect: '/dashboard',
  },
  {
    path: '/dashboard',
    name: 'dashboard',
    component: () => import('./views/DashboardView.vue'),
    meta: {
      title: 'Dashboard',
      requiresAuth: true,
      breadcrumbs: [{ title: 'Dashboard' }],
    },
  },
]
