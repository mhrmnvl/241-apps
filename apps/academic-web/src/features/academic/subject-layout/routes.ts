import type { RouteRecordRaw } from 'vue-router'

export const subjectLayoutRoutes: RouteRecordRaw[] = [
  {
    path: '/learning/subject-order',
    name: 'subject-order',
    component: () => import('./views/SubjectLayoutView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'subjects.read',
      title: 'Urutan Mapel',
      breadcrumbs: [
        { title: 'Pembelajaran', href: '#' },
        { title: 'Urutan Mapel' },
      ],
    },
  },
]
