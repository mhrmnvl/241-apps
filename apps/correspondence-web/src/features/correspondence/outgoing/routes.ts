import type { RouteRecordRaw } from 'vue-router'

export const outgoingRoutes: RouteRecordRaw[] = [
  {
    path: 'outgoing',
    name: 'correspondence-outgoing-list',
    component: () => import('./views/OutgoingListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'correspondence-letters.read',
      title: 'Surat Keluar · Persuratan',
      breadcrumbs: [
        { title: 'Persuratan', href: '#' },
        { title: 'Surat Keluar' },
      ],
    },
  },
  {
    path: 'outgoing/new',
    name: 'correspondence-outgoing-new',
    component: () => import('./views/OutgoingEditorView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'correspondence-letters.create',
      title: 'Buat Surat Keluar · Persuratan',
      breadcrumbs: [
        { title: 'Persuratan', href: '#' },
        { title: 'Surat Keluar', href: '/outgoing' },
        { title: 'Buat Surat Keluar' },
      ],
    },
  },
  {
    path: 'outgoing/:id',
    name: 'correspondence-outgoing-detail',
    component: () => import('./views/OutgoingEditorView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'correspondence-letters.read',
      title: 'Detail Surat Keluar · Persuratan',
      breadcrumbs: [
        { title: 'Persuratan', href: '#' },
        { title: 'Surat Keluar', href: '/outgoing' },
        { title: 'Detail Surat' },
      ],
    },
  },
  {
    path: 'outgoing/:id/print',
    name: 'correspondence-outgoing-print',
    component: () => import('./views/OutgoingPrintView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'correspondence-letters.read',
      title: 'Cetak Surat Keluar · Persuratan',
      breadcrumbs: [
        { title: 'Persuratan', href: '#' },
        { title: 'Surat Keluar', href: '/outgoing' },
        { title: 'Cetak Surat' },
      ],
    },
  },
]
