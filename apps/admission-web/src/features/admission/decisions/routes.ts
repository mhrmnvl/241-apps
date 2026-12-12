import type { RouteRecordRaw } from 'vue-router'

export const decisionRoutes: RouteRecordRaw[] = [
  {
    path: '/admin/decisions',
    name: 'admin-decisions',
    component: () => import('./views/DecisionListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admission-decisions.read',
      title: 'Keputusan',
      description: 'Terima atau tolak pendaftar yang sudah terverifikasi.',
      breadcrumbs: [{ title: 'Keputusan' }],
    },
  },
]
