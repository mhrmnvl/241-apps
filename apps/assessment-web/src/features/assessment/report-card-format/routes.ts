import type { RouteRecordRaw } from 'vue-router'

export const reportCardFormatRoutes: RouteRecordRaw[] = [
  {
    path: '/settings/report-card',
    name: 'report-card-format-settings',
    component: () => import('./views/ReportCardFormatSettingsView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'report-cards.update',
      title: 'Pengaturan Rapor',
      breadcrumbs: [
        { title: 'Penilaian', href: '#' },
        { title: 'Pengaturan Rapor' },
      ],
    },
  },
]
