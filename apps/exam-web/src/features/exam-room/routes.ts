import type { RouteRecordRaw } from 'vue-router'

const crumbs = (title: string, href: string) => [
  { title: 'Ujian', href: '#' },
  { title: 'Monitoring', href: '/exam/rooms' },
  { title, href },
]

export const examRoomRoutes: RouteRecordRaw[] = [
  {
    path: '/exam/rooms/period/:eventId/:dayId?/:subjectId?',
    name: 'ExamRoomOverviewPeriod',
    component: () => import('./views/RoomOverviewListView.vue'),
    meta: {
      title: 'Monitoring',
      requiresAuth: true,
      requiredAnyPermission: [
        'exam-rooms.supervise',
        'exam-rooms.technician',
        'exam-rooms.manage-all',
      ],
      breadcrumbs: crumbs('Monitoring', '/exam/rooms'),
    },
  },
  {
    path: '/exam/rooms',
    name: 'ExamRoomOverview',
    component: () => import('./views/RoomOverviewListView.vue'),
    meta: {
      title: 'Monitoring',
      requiresAuth: true,
      requiredAnyPermission: [
        'exam-rooms.supervise',
        'exam-rooms.technician',
        'exam-rooms.read-all',
        'exam-rooms.manage-all',
      ],
      breadcrumbs: crumbs('Monitoring', '/exam/rooms'),
    },
  },
  {
    path: '/exam/monitoring/:eventId?/:dayId?/:subjectId?',
    name: 'ExamRoomsLive',
    component: () => import('./views/RoomsLiveView.vue'),
    meta: {
      title: 'Monitoring Semua Ruang',
      requiresAuth: true,
      requiredAnyPermission: [
        'exam-rooms.technician',
        'exam-rooms.read-all',
        'exam-rooms.manage-all',
      ],
      breadcrumbs: crumbs('Monitoring Semua Ruang', '/exam/monitoring'),
    },
  },
  {
    path: '/exam/rooms/:roomId',
    name: 'ExamRoomMonitor',
    component: () => import('./views/RoomMonitorDetailView.vue'),
    meta: {
      title: 'Pemantauan Ruangan',
      requiresAuth: true,
      requiredAnyPermission: [
        'exam-rooms.supervise',
        'exam-rooms.technician',
        'exam-rooms.read-all',
        'exam-rooms.manage-all',
      ],
      breadcrumbs: crumbs('Pemantauan Ruangan', '#'),
    },
  },
]
