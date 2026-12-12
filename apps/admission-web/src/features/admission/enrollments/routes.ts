import type { RouteRecordRaw } from 'vue-router'

export const enrollmentRoutes: RouteRecordRaw[] = [
  {
    path: '/admin/enrollments',
    name: 'admin-enrollments',
    component: () => import('./views/EnrollmentListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admission-enrollments.read',
      title: 'Daftar Ulang',
      description:
        'Susun NIS dan proses pendaftar yang diterima menjadi santri.',
      breadcrumbs: [{ title: 'Daftar Ulang' }],
    },
  },
]
