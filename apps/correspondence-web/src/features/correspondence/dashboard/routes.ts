import type { RouteRecordRaw } from 'vue-router'

export const dashboardRoutes: RouteRecordRaw[] = [
  {
    path: '',
    name: 'correspondence-dashboard',
    component: () => import('./views/DashboardView.vue'),
    meta: {
      requiresAuth: true,
      requiredAnyPermission: [
        'correspondence-letters.read',
        'correspondence-incoming.read',
        'correspondence-dispositions.read',
      ],
      title: 'Dasbor · 241 Persuratan',
      breadcrumbs: [{ title: 'Ringkasan', href: '#' }, { title: 'Dasbor' }],
    },
  },
]
