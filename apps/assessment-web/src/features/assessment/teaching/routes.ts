import type { RouteRecordRaw } from 'vue-router'

export const teachingRoutes: RouteRecordRaw[] = [
  {
    path: '/teaching',
    name: 'teaching-directory',
    component: () => import('./views/TeachingDirectoryView.vue'),
    meta: {
      title: 'Daftar Kelas Mengajar',
      requiredPermission: 'teaching-assignments.read',
      breadcrumbs: [
        { title: 'Penilaian', href: '#' },
        { title: 'Daftar Kelas Mengajar', href: '/teaching' },
      ],
    },
  },
  {
    path: '/assessment/empty-teaching-assignments',
    name: 'empty-teaching-assignments',
    component: () => import('./views/EmptyTeachingAssignmentsView.vue'),
    meta: {
      title: 'Penugasan Kosong',
      requiredPermission: 'teaching-assignments.delete',
    },
  },
  {
    path: '/teaching/:teachingAssignmentId',
    name: 'teaching-class',
    component: () => import('./views/TeachingClassView.vue'),
    meta: {
      title: 'Kelas Mengajar',
      requiredPermission: 'assessment-items.read',
    },
  },
]
