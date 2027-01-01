import type { RouteRecordRaw } from 'vue-router'

export const academicYearSetupRoutes: RouteRecordRaw[] = [
  {
    path: '/academic/academic-year/setup',
    name: 'academic-year-setup',
    component: () => import('./views/AcademicYearSetupView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'academic-years.update',
      title: 'Siapkan Tahun Ajaran',
      breadcrumbs: [
        { title: 'Akademik', href: '#' },
        { title: 'Tahun Ajaran', href: '/academic/academic-year' },
        { title: 'Siapkan Tahun Ajaran' },
      ],
    },
  },
]
