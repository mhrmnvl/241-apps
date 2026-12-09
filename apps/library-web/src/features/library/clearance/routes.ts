import type { RouteRecordRaw } from 'vue-router'

export const clearanceRoutes: RouteRecordRaw[] = [
  {
    path: 'clearance',
    name: 'library-clearance',
    component: () => import('./views/ClearanceView.vue'),
    meta: {
      title: 'Bebas Pustaka',
      requiresAuth: true,
      requiredPermission: 'library-clearance.read',
      breadcrumbs: [{ title: 'Bebas Pustaka' }],
    },
  },
]
