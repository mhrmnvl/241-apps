import type { RouteRecordRaw } from 'vue-router'

export const extracurricularRoutes: RouteRecordRaw[] = [
  {
    path: '/student/extracurricular',
    name: 'extracurriculars',
    component: () => import('./views/ExtracurricularView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'extracurriculars.read',
      title: 'Ekstrakurikuler',
      breadcrumbs: [
        { title: 'Kesiswaan', href: '#' },
        { title: 'Ekstrakurikuler' },
      ],
    },
  },
]
