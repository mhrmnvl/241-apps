import type { RouteRecordRaw } from 'vue-router'

export const circulationRoutes: RouteRecordRaw[] = [
  {
    path: 'circulation',
    name: 'library-circulation-desk',
    component: () => import('./views/CirculationDeskView.vue'),
    meta: {
      title: 'Meja Sirkulasi',
      requiresAuth: true,
      requiredPermission: 'library-loans.manage',
      breadcrumbs: [{ title: 'Meja Sirkulasi' }],
    },
  },
  {
    path: 'loans',
    name: 'library-loans',
    component: () => import('./views/LoansListView.vue'),
    meta: {
      title: 'Daftar Pinjaman',
      requiresAuth: true,
      requiredPermission: 'library-loans.read',
      breadcrumbs: [{ title: 'Daftar Pinjaman' }],
    },
  },
]
