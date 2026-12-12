import type { RouteRecordRaw } from 'vue-router'

export const leaveTypeRoutes: RouteRecordRaw[] = [
  {
    path: '/attendance/leave-types',
    name: 'PresenceLeaveTypes',
    component: () => import('./views/LeaveTypeView.vue'),
    meta: {
      requiresAuth: true,
      title: 'Jenis Izin & Cuti',
      requiredPermission: 'leave-types.read',
      breadcrumbs: [
        { title: 'Beranda', href: '/dashboard' },
        { title: 'Jenis Izin & Cuti' },
      ],
    },
  },
]
