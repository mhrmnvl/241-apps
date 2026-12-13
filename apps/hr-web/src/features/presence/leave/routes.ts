import type { RouteRecordRaw } from 'vue-router'

export const leaveRoutes: RouteRecordRaw[] = [
  {
    path: '/attendance/my-leave',
    name: 'PresenceMyLeave',
    component: () => import('./views/MyLeaveView.vue'),
    meta: {
      requiresAuth: true,
      title: 'Izin & Cuti Saya',
      requiredPermission: 'leave-requests.read-own',
      breadcrumbs: [
        { title: 'Beranda', href: '/dashboard' },
        { title: 'Izin & Cuti Saya' },
      ],
    },
  },
  {
    path: '/attendance/leave-approvals',
    name: 'PresenceLeaveApprovals',
    component: () => import('./views/LeaveApprovalView.vue'),
    meta: {
      requiresAuth: true,
      title: 'Persetujuan Izin & Cuti',
      requiredPermission: 'leave-requests.approve',
      breadcrumbs: [
        { title: 'Beranda', href: '/dashboard' },
        { title: 'Persetujuan Izin & Cuti' },
      ],
    },
  },
]
