import type { RouteRecordRaw } from 'vue-router'

export const semesterTypeRoutes: RouteRecordRaw[] = [
  {
    path: '/setting/semester-type',
    name: 'SemesterTypeList',
    component: () => import('./views/SemesterTypeListView.vue'),
    meta: {
      title: 'Tipe Semester',
      requiresAuth: true,
      requiredPermission: 'academic-calendar-types.read',
      breadcrumbs: [
        { title: 'Pengaturan', href: '#' },
        { title: 'Tipe Semester', href: '/setting/semester-type' },
      ],
    },
  },
]
