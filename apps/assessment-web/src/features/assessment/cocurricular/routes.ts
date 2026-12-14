import type { RouteRecordRaw } from 'vue-router'

export const cocurricularRoutes: RouteRecordRaw[] = [
  {
    path: '/cocurricular',
    name: 'cocurricular',
    component: () => import('./views/CocurricularView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'cocurricular-scores.read',
      title: 'Kokurikuler',
      breadcrumbs: [{ title: 'Kokurikuler' }],
    },
  },
]
