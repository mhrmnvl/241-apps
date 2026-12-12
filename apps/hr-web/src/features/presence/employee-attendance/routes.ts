import type { RouteRecordRaw } from 'vue-router'

export const employeeAttendanceRoutes: RouteRecordRaw[] = [
  {
    path: '/attendance/employee-attendance',
    name: 'EmployeeAttendance',
    component: () => import('./views/EmployeeAttendanceView.vue'),
    meta: {
      requiresAuth: true,
      title: 'Kehadiran Pegawai',
      requiredPermission: 'presence-records.read',
      breadcrumbs: [
        { title: 'Beranda', href: '/dashboard' },
        { title: 'Kehadiran Pegawai' },
      ],
    },
  },
  {
    path: '/attendance/summary',
    name: 'AttendanceSummary',
    component: () => import('./views/MonthlyRecapView.vue'),
    meta: {
      requiresAuth: true,
      title: 'Rekap Kehadiran',
      requiredPermission: 'presence-records.read',
      breadcrumbs: [
        { title: 'Beranda', href: '/dashboard' },
        { title: 'Rekap Kehadiran' },
      ],
    },
  },
  {
    path: '/attendance/my-attendance',
    name: 'MyAttendance',
    component: () => import('./views/MyAttendanceView.vue'),
    meta: {
      requiresAuth: true,
      title: 'Kehadiran Saya',
      requiredPermission: 'presence-records.read-own',
      breadcrumbs: [
        { title: 'Beranda', href: '/dashboard' },
        { title: 'Kehadiran Saya' },
      ],
    },
  },
]
