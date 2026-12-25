import type { RouteRecordRaw } from 'vue-router'

export const incomingRoutes: RouteRecordRaw[] = [
  {
    path: 'incoming',
    name: 'correspondence-incoming',
    component: () => import('./views/IncomingListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'correspondence-incoming.read',
      title: 'Surat Masuk · Persuratan',
      breadcrumbs: [
        { title: 'Persuratan', href: '#' },
        { title: 'Surat Masuk' },
      ],
    },
  },
  {
    path: 'incoming/:id',
    name: 'correspondence-incoming-detail',
    component: () => import('./views/IncomingDetailView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'correspondence-incoming.read',
      title: 'Detail Surat Masuk · Persuratan',
      breadcrumbs: [
        { title: 'Persuratan', href: '#' },
        { title: 'Surat Masuk', href: '/incoming' },
        { title: 'Detail Surat Masuk' },
      ],
    },
  },
]
