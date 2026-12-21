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
  {
    path: '/cocurricular/:classroomId',
    name: 'cocurricular-classroom',
    component: () => import('./views/CocurricularView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'cocurricular-scores.read',
      title: 'Kokurikuler',
      breadcrumbs: [
        { title: 'Tugas Tambahan', href: '#' },
        { title: 'Kokurikuler', href: '#' },
      ],
    },
  },
]
