import type { RouteRecordRaw } from 'vue-router'

export const ethicsRoutes: RouteRecordRaw[] = [
  {
    path: 'ethics',
    name: 'counseling-ethics',
    component: () => import('./views/EthicsView.vue'),
    meta: {
      title: 'Kode Etik Santri · 241 BK & Kesantrian',
      requiresAuth: true,
      requiredPermission: 'counseling-ethics.read',
      breadcrumbs: [{ title: 'Kode Etik Santri' }],
    },
  },
]
