import type { RouteRecordRaw } from 'vue-router'

export const assessmentItemRoutes: RouteRecordRaw[] = [
  {
    path: '/assessment/tasks',
    name: 'AssessmentItems',
    component: () => import('./views/AssessmentItemListView.vue'),
    meta: {
      title: 'Daftar Tugas',
      category: 'CLASSWORK',
      requiresAuth: true,
      requiredPermission: 'assessment-items.read',
      breadcrumbs: [
        { title: 'Penilaian', href: '#' },
        { title: 'Penilaian Harian', href: '#' },
        { title: 'Daftar Tugas', href: '/assessment/tasks' },
      ],
    },
  },
  {
    path: '/assessment/items',
    name: 'AssessmentGrading',
    component: () => import('./views/AssessmentGradingListView.vue'),
    meta: {
      title: 'Butir Penilaian',
      category: 'CLASSWORK',
      requiresAuth: true,
      requiredPermission: 'student-scores.read',
      breadcrumbs: [
        { title: 'Penilaian', href: '#' },
        { title: 'Penilaian Harian', href: '#' },
        { title: 'Butir Penilaian', href: '/assessment/items' },
      ],
    },
  },
]
