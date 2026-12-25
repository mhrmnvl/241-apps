import type { RouteRecordRaw } from 'vue-router'

export const circulationRoutes: RouteRecordRaw[] = [
  {
    path: '/loans',
    name: 'inventory-loans',
    component: () => import('./views/LoanListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'inventory-loans.read',
      title: 'Transaksi Peminjaman',
      description: 'Kelola peminjaman dan pengembalian aset sekolah.',
      breadcrumbs: [
        { title: 'Inventaris', href: '#' },
        { title: 'Transaksi Peminjaman' },
      ],
    },
  },
  {
    path: '/loans/create',
    name: 'inventory-loans-create',
    component: () => import('./views/LoanCreateView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'inventory-loans.create',
      title: 'Pinjam Aset',
      description: 'Ajukan permohonan peminjaman logistik sekolah baru.',
      breadcrumbs: [
        { title: 'Inventaris', href: '/loans' },
        { title: 'Transaksi Peminjaman', href: '/loans' },
        { title: 'Pinjam Aset' },
      ],
    },
  },
  {
    path: '/history',
    name: 'inventory-history',
    component: () => import('./views/CirculationHistoryView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'inventory-loans.read',
      title: 'Riwayat Sirkulasi',
      description: 'Pantau riwayat pergerakan dan sirkulasi aset.',
      breadcrumbs: [
        { title: 'Inventaris', href: '#' },
        { title: 'Riwayat Sirkulasi' },
      ],
    },
  },
]
