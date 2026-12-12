import type { RouteRecordRaw } from 'vue-router'

export const portalHomeRoutes: RouteRecordRaw[] = [
  {
    path: '',
    name: 'portal-home',
    component: () => import('./views/HomeView.vue'),
    meta: { title: 'MTs Persis 241 Al-Ikhlash', fullBleed: true },
  },
]

export const portalHomepageAdminRoutes: RouteRecordRaw[] = [
  {
    path: '/admin/home',
    name: 'admin-homepage-settings',
    component: () => import('./views/HomepageSectionSettingsView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'portal-settings.read',
      title: 'Pengaturan Beranda',
      breadcrumbs: [{ title: 'Pengaturan Portal' }, { title: 'Beranda' }],
    },
  },
]
