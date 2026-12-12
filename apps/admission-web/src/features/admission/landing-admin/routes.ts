import type { RouteRecordRaw } from 'vue-router'

export const landingAdminRoutes: RouteRecordRaw[] = [
  {
    path: '/admin/landing',
    name: 'admin-landing',
    component: () => import('./views/LandingSettingsView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admission-landing.read',
      title: 'Pengaturan Halaman Depan',
    },
  },
]
