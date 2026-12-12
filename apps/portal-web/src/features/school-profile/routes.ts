import type { RouteRecordRaw } from 'vue-router'

export const portalSchoolProfileRoutes: RouteRecordRaw[] = [
  {
    path: '/admin/profile',
    name: 'admin-school-profile',
    component: () => import('./views/SchoolProfileSettingsView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'portal-settings.read',
      title: 'Profil Madrasah',
      breadcrumbs: [
        { title: 'Pengaturan Portal' },
        { title: 'Profil Madrasah' },
      ],
    },
  },
]

export const portalSchoolProfilePreviewRoutes: RouteRecordRaw[] = [
  {
    path: '/admin/profile/preview',
    name: 'admin-school-profile-preview',
    component: () => import('./views/SchoolProfilePreviewView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'portal-settings.read',
      title: 'Pratinjau Profil Madrasah',
    },
  },
]
