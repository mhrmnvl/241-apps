import type { RouteRecordRaw } from 'vue-router'

export const finesRoutes: RouteRecordRaw[] = [
  {
    path: 'fines',
    name: 'library-fines',
    component: () => import('./views/FinesListView.vue'),
    meta: {
      title: 'Denda Perpustakaan',
      requiresAuth: true,
      requiredPermission: 'library-fines.read',
      breadcrumbs: [{ title: 'Denda' }],
    },
  },
]
