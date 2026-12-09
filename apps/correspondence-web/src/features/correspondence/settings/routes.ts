import type { RouteRecordRaw } from 'vue-router'

export const settingsRoutes: RouteRecordRaw[] = [
  {
    path: 'settings',
    name: 'correspondence-settings',
    component: () => import('./views/SettingsView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'correspondence-settings.read',
      title: 'Pengaturan · 241 Persuratan',
      breadcrumbs: [
        { title: 'Pengaturan', href: '#' },
        { title: 'Pengaturan Kop & Penandatangan' },
      ],
    },
  },
]
