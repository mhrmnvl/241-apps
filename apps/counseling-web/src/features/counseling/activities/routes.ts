import type { RouteRecordRaw } from 'vue-router'

export const activitiesRoutes: RouteRecordRaw[] = [
  {
    path: 'activities',
    name: 'counseling-activities',
    component: () => import('./views/ActivitiesView.vue'),
    meta: {
      title: 'Arsip Kegiatan · 241 BK & Kesantrian',
      requiresAuth: true,
      requiredPermission: 'counseling-activities.read',
      breadcrumbs: [{ title: 'Arsip Kegiatan' }],
    },
  },
  {
    path: 'activities/:id',
    name: 'counseling-activity-detail',
    component: () => import('./views/ActivityDetailView.vue'),
    meta: {
      title: 'Detail Kegiatan · 241 BK & Kesantrian',
      requiresAuth: true,
      requiredPermission: 'counseling-activities.read',
      breadcrumbs: [
        { title: 'Arsip Kegiatan', href: '/activities' },
        { title: 'Detail Kegiatan' },
      ],
    },
  },
]
