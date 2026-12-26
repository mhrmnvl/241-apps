import type { RouteRecordRaw } from 'vue-router'

export const homeroomRoutes: RouteRecordRaw[] = [
  {
    path: '/class-teacher/ledger',
    name: 'homeroom-ledger',
    component: () => import('./views/LedgerView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'homeroom-records.read',
      title: 'Legger',
      breadcrumbs: [{ title: 'Wali Kelas', href: '#' }, { title: 'Legger' }],
    },
  },
  {
    path: '/class-teacher/students',
    name: 'homeroom-students',
    component: () => import('./views/HomeroomStudentsView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'homeroom-records.read',
      title: 'Data Siswa',
      breadcrumbs: [
        { title: 'Tugas Tambahan', href: '#' },
        { title: 'Wali Kelas', href: '#' },
        { title: 'Data Siswa' },
      ],
    },
  },
  {
    path: '/class-teacher/attendance',
    name: 'homeroom-attendance',
    component: () => import('./views/HomeroomAttendanceView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'homeroom-records.read',
      title: 'Absen Siswa',
      breadcrumbs: [
        { title: 'Tugas Tambahan', href: '#' },
        { title: 'Wali Kelas', href: '#' },
        { title: 'Absen Siswa' },
      ],
    },
  },
  {
    path: '/class-teacher/report-data',
    name: 'homeroom-report-card-data',
    component: () => import('./views/HomeroomDataView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'homeroom-records.read',
      title: 'Data Rapor',
      breadcrumbs: [
        { title: 'Wali Kelas', href: '#' },
        { title: 'Data Rapor' },
      ],
    },
  },
  {
    path: '/class-teacher/conduct',
    name: 'homeroom-conduct',
    component: () => import('./views/HomeroomConductView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'homeroom-records.read',
      title: 'Sikap Siswa',
      breadcrumbs: [
        { title: 'Tugas Tambahan', href: '#' },
        { title: 'Wali Kelas', href: '#' },
        { title: 'Sikap Siswa' },
      ],
    },
  },
  {
    path: '/class-teacher/notes',
    name: 'homeroom-notes',
    component: () => import('./views/HomeroomNotesView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'homeroom-records.read',
      title: 'Catatan Wali Kelas',
      breadcrumbs: [
        { title: 'Tugas Tambahan', href: '#' },
        { title: 'Wali Kelas', href: '#' },
        { title: 'Catatan Wali Kelas' },
      ],
    },
  },
  {
    path: '/class-teacher/achievements',
    name: 'homeroom-achievements',
    component: () => import('./views/HomeroomAchievementsView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'homeroom-records.read',
      title: 'Prestasi',
      breadcrumbs: [
        { title: 'Tugas Tambahan', href: '#' },
        { title: 'Wali Kelas', href: '#' },
        { title: 'Prestasi' },
      ],
    },
  },
  {
    path: '/class-teacher/score-status',
    name: 'homeroom-score-status',
    component: () => import('./views/HomeroomScoreStatusView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'homeroom-records.read',
      title: 'Status Nilai',
      breadcrumbs: [
        { title: 'Tugas Tambahan', href: '#' },
        { title: 'Wali Kelas', href: '#' },
        { title: 'Status Nilai' },
      ],
    },
  },
  {
    path: '/class-teacher/my-ledger',
    name: 'homeroom-my-ledger',
    component: () => import('./views/HomeroomLedgerView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'homeroom-records.read',
      title: 'Legger',
      breadcrumbs: [
        { title: 'Tugas Tambahan', href: '#' },
        { title: 'Wali Kelas', href: '#' },
        { title: 'Legger' },
      ],
    },
  },
  {
    path: '/class-teacher/report-card',
    name: 'homeroom-report-card',
    component: () => import('./views/HomeroomReportCardView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'homeroom-records.read',
      title: 'Rapor Siswa',
      breadcrumbs: [
        { title: 'Tugas Tambahan', href: '#' },
        { title: 'Wali Kelas', href: '#' },
        { title: 'Rapor Siswa' },
      ],
    },
  },
]
