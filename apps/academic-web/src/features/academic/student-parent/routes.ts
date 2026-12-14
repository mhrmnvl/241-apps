import type { RouteRecordRaw } from 'vue-router'

export const studentParentRoutes: RouteRecordRaw[] = [
  {
    path: '/data/parent-relation',
    name: 'student-parent',
    component: () => import('./views/StudentParentView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'students.update',
      title: 'Relasi Siswa – Orang Tua',
      breadcrumbs: [
        { title: 'Kesiswaan', href: '#' },
        { title: 'Relasi Orang Tua', href: '/data/parent-relation' },
      ],
    },
  },
]
