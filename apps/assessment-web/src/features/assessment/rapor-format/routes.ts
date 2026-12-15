import type { RouteRecordRaw } from 'vue-router'

export const raporFormatRoutes: RouteRecordRaw[] = [
  {
    path: '/settings/report-card',
    name: 'rapor-format-settings',
    component: () => import('./views/RaporFormatSettingsView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'report-cards.update',
      title: 'Pengaturan Rapor',
      breadcrumbs: [
        { title: 'Pengaturan', href: '#' },
        { title: 'Pengaturan Rapor' },
      ],
    },
  },
]
