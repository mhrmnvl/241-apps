import type { RouteRecordRaw } from 'vue-router'

export const raporRoutes: RouteRecordRaw[] = [
  {
    path: '/my/absence',
    name: 'my-absence',
    component: () => import('./views/MyLearningSectionView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'student-scores.read-own',
      learningSection: 'absence',
      title: 'Kehadiran',
      breadcrumbs: [
        { title: 'Hasil Belajar', href: '#' },
        { title: 'Kehadiran' },
      ],
    },
  },
  {
    path: '/my/conduct',
    name: 'my-conduct',
    component: () => import('./views/MyLearningSectionView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'student-scores.read-own',
      learningSection: 'conduct',
      title: 'Sikap',
      breadcrumbs: [{ title: 'Hasil Belajar', href: '#' }, { title: 'Sikap' }],
    },
  },
  {
    path: '/my/extracurricular',
    name: 'my-extracurricular',
    component: () => import('./views/MyLearningSectionView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'student-scores.read-own',
      learningSection: 'extracurricular',
      title: 'Ekstrakurikuler',
      breadcrumbs: [
        { title: 'Hasil Belajar', href: '#' },
        { title: 'Ekstrakurikuler' },
      ],
    },
  },
  {
    path: '/my/cocurricular',
    name: 'my-cocurricular',
    component: () => import('./views/MyLearningSectionView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'student-scores.read-own',
      learningSection: 'cocurricular',
      title: 'Kokurikuler',
      breadcrumbs: [
        { title: 'Hasil Belajar', href: '#' },
        { title: 'Kokurikuler' },
      ],
    },
  },
  {
    path: '/my/achievements',
    name: 'my-achievements',
    component: () => import('./views/MyLearningSectionView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'student-scores.read-own',
      learningSection: 'achievements',
      title: 'Prestasi',
      breadcrumbs: [
        { title: 'Hasil Belajar', href: '#' },
        { title: 'Prestasi' },
      ],
    },
  },
  {
    path: '/my/report-card',
    name: 'my-rapor',
    component: () => import('./views/MyRaporView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'report-cards.read-own',
      title: 'Rapor',
      breadcrumbs: [{ title: 'Hasil Belajar', href: '#' }, { title: 'Rapor' }],
    },
  },
  {
    path: '/report-card',
    name: 'rapor',
    component: () => import('./views/RaporView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'report-cards.read',
      title: 'Rapor Siswa',
      breadcrumbs: [{ title: 'Rapor', href: '#' }, { title: 'Rapor Siswa' }],
    },
  },
  {
    path: '/report-card/print',
    name: 'rapor-print',
    component: () => import('./views/PrintRaporView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'homeroom-records.read',
      title: 'Cetak Rapor',
      breadcrumbs: [{ title: 'Rapor', href: '#' }, { title: 'Cetak Rapor' }],
    },
  },
]
