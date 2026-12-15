import type { RouteRecordRaw } from 'vue-router'

export const rdmRoutes: RouteRecordRaw[] = [
  {
    path: '/settings/rdm',
    name: 'rdm-settings',
    component: () => import('./views/RdmSettingView.vue'),
    meta: {
      title: 'Pengaturan Ekspor Nilai',
      requiresAuth: true,
      requiredPermission: 'assessment-settings.read',
      breadcrumbs: [
        { title: 'Pengaturan', href: '#' },
        { title: 'Ekspor Nilai' },
      ],
    },
  },
  {
    path: '/assessment/score-exchange',
    name: 'classwork-export',
    component: () => import('./views/ScoreExportView.vue'),
    meta: {
      title: 'Impor/Ekspor Nilai',
      exportKind: 'sumatif',
      breadcrumbs: [
        { title: 'Penilaian Harian', href: '#' },
        { title: 'Impor/Ekspor Nilai' },
      ],
      requiresAuth: true,
      requiredPermission: 'assessment-items.rdm',
    },
  },
  {
    path: '/exam-score/export',
    name: 'exam-export',
    component: () => import('./views/ScoreExportView.vue'),
    meta: {
      title: 'Ekspor Nilai SAS',
      exportKind: 'sas',
      breadcrumbs: [{ title: 'Ujian', href: '#' }, { title: 'Ekspor Nilai' }],
      requiresAuth: true,
      requiredPermission: 'assessment-items.rdm',
    },
  },
  {
    path: '/assessment/rdm-push',
    name: 'rdm-push-all',
    component: () => import('./views/RdmPushAllView.vue'),
    meta: {
      title: 'Kirim ke RDM',
      breadcrumbs: [
        { title: 'Penilaian Harian', href: '#' },
        { title: 'Kirim ke RDM' },
      ],
      requiresAuth: true,
      requiredPermission: 'assessment-items.rdm-push-all',
    },
  },
]
