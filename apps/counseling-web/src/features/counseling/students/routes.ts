import type { RouteRecordRaw } from 'vue-router'

export const studentProfileRoutes: RouteRecordRaw[] = [
  {
    path: 'students',
    name: 'counseling-students',
    component: () => import('./views/StudentProfileView.vue'),
    meta: {
      title: 'Profil Pembinaan · 241 BK & Kesantrian',
      requiresAuth: true,
      requiredPermission: 'counseling-dashboard.read',
      breadcrumbs: [{ title: 'Profil Pembinaan' }],
    },
  },
  {
    path: 'students/:studentId',
    name: 'counseling-student-detail',
    component: () => import('./views/StudentProfileView.vue'),
    meta: {
      title: 'Profil Pembinaan Santri · 241 BK & Kesantrian',
      requiresAuth: true,
      requiredPermission: 'counseling-dashboard.read',
      breadcrumbs: [
        { title: 'Profil Pembinaan', href: '/students' },
        { title: 'Detail Santri' },
      ],
    },
  },
]
