import type { RouteRecordRaw } from 'vue-router'

export const letterSettingsRoutes: RouteRecordRaw[] = [
  {
    path: 'letter-settings',
    name: 'counseling-letter-settings',
    component: () => import('./views/LetterSettingsView.vue'),
    meta: {
      title: 'Pengaturan Surat · 241 BK & Kesantrian',
      requiresAuth: true,
      requiredPermission: 'counseling-letters.settings',
      breadcrumbs: [{ title: 'Pengaturan Surat' }],
    },
  },
]
