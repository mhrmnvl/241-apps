import type { RouteRecordRaw } from 'vue-router'

export const dashboardRoutes: RouteRecordRaw[] = [
  {
    path: '',
    name: 'finance-dashboard',
    component: () => import('./views/DashboardView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'finance-dashboards.read',
      title: 'Dasbor Keuangan',
      breadcrumbs: [
        { title: 'Ringkasan', href: '#' },
        { title: 'Dasbor Keuangan' },
      ],
    },
  },
]
