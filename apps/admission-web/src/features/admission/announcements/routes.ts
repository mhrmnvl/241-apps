import type { RouteRecordRaw } from 'vue-router'

export const announcementRoutes: RouteRecordRaw[] = [
  {
    path: '/admin/announcements',
    name: 'admin-announcements',
    component: () => import('./views/AnnouncementListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admission-announcements.read',
      title: 'Pengumuman PPDB',
      breadcrumbs: [
        { title: 'Admin PPDB', href: '/admin' },
        { title: 'Pengumuman', href: '/admin/announcements' },
      ],
    },
  },
]
