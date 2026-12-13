import type { RouteRecordRaw } from 'vue-router'

export const credentialRoutes: RouteRecordRaw[] = [
  {
    path: '/attendance/cards',
    name: 'PresenceCredentials',
    component: () => import('./views/CredentialListView.vue'),
    meta: {
      requiresAuth: true,
      title: 'Kartu Presensi',
      requiredPermission: 'presence-credentials.read',
      breadcrumbs: [
        { title: 'Beranda', href: '/dashboard' },
        { title: 'Kartu Presensi' },
      ],
    },
  },
  {
    path: '/attendance/cards/print',
    name: 'PresenceCardsPrint',
    component: () => import('./views/CardPrintSheet.vue'),
    props: (route) => {
      const raw = route.query.userIds
      const list = Array.isArray(raw)
        ? raw.filter((v): v is string => typeof v === 'string')
        : typeof raw === 'string'
          ? raw.split(',')
          : []
      return { userIds: list.filter(Boolean) }
    },
    meta: {
      requiresAuth: true,
      title: 'Cetak Kartu',
      requiredPermission: 'presence-credentials.read',
      breadcrumbs: [
        { title: 'Beranda', href: '/dashboard' },
        { title: 'Kartu Presensi', href: '/attendance/cards' },
        { title: 'Cetak Kartu' },
      ],
    },
  },
]
