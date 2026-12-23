import type { RouteRecordRaw } from 'vue-router'

export const persisReportRoutes: RouteRecordRaw[] = [
  {
    path: '/assessment/persis-report',
    name: 'persis-report',
    component: () => import('./views/PersisReportView.vue'),
    meta: {
      title: 'Rapor Digital PERSIS',
      requiresAuth: true,
      requiredPermission: 'persis-reports.manage',
      breadcrumbs: [
        { title: 'Penilaian', href: '#' },
        { title: 'Rapor Digital PERSIS' },
      ],
    },
  },
  {
    path: '/settings/persis-report',
    name: 'persis-report-settings',
    component: () => import('./views/PersisReportSettingView.vue'),
    meta: {
      title: 'Pengaturan Rapor Digital',
      requiresAuth: true,
      requiredPermission: 'persis-reports.manage',
      breadcrumbs: [
        { title: 'Pengaturan', href: '#' },
        { title: 'Pengaturan Rapor Digital' },
      ],
    },
  },
]
