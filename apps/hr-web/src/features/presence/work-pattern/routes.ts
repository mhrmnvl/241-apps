import type { RouteRecordRaw } from 'vue-router'

export const workPatternRoutes: RouteRecordRaw[] = [
  {
    path: '/attendance/shifts',
    name: 'WorkPatterns',
    component: () => import('./views/WorkPatternListView.vue'),
    meta: {
      requiresAuth: true,
      title: 'Pola Kerja',
      requiredPermission: 'work-patterns.read',
      breadcrumbs: [
        { title: 'Beranda', href: '/dashboard' },
        { title: 'Pola Kerja' },
      ],
    },
  },
  {
    path: '/attendance/shift-assignments',
    name: 'WorkPatternAssignments',
    component: () => import('./views/WorkPatternAssignmentView.vue'),
    meta: {
      requiresAuth: true,
      title: 'Penetapan Pola Kerja',
      requiredPermission: 'work-patterns.read',
      breadcrumbs: [
        { title: 'Beranda', href: '/dashboard' },
        { title: 'Penetapan Pola Kerja' },
      ],
    },
  },
  {
    path: '/attendance/holidays',
    name: 'NonWorkingDays',
    component: () => import('./views/NonWorkingDayListView.vue'),
    meta: {
      requiresAuth: true,
      title: 'Hari Libur',
      requiredPermission: 'non-working-days.read',
      breadcrumbs: [
        { title: 'Beranda', href: '/dashboard' },
        { title: 'Hari Libur' },
      ],
    },
  },
  {
    path: '/attendance/periods',
    name: 'AttendancePeriods',
    component: () => import('./views/AttendancePeriodView.vue'),
    meta: {
      requiresAuth: true,
      title: 'Periode Kehadiran',
      requiredPermission: 'presence-periods.read',
      breadcrumbs: [
        { title: 'Beranda', href: '/dashboard' },
        { title: 'Periode Kehadiran' },
      ],
    },
  },
]
