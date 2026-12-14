import type { RouteRecordRaw } from 'vue-router'

export const transactionsRoutes: RouteRecordRaw[] = [
  {
    path: 'transactions',
    name: 'finance-transactions',
    component: () => import('./views/TransactionsView.vue'),
    meta: {
      requiresAuth: true,
      requiredAnyPermission: [
        'finance-transactions.create',
        'finance-transactions.approve',
      ],
      title: 'Kas Harian',
      breadcrumbs: [
        { title: 'Kas & Bank', href: '#' },
        { title: 'Kas Harian' },
      ],
    },
  },
  {
    path: 'transactions/new',
    name: 'finance-transaction-create',
    component: () => import('./views/TransactionFormView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'finance-transactions.create',
      title: 'Tambah Transaksi Kas',
      breadcrumbs: [
        { title: 'Kas & Bank', href: '#' },
        { title: 'Kas Harian', href: '/transactions' },
        { title: 'Tambah Transaksi' },
      ],
    },
  },
  {
    path: 'transactions/:id/edit',
    name: 'finance-transaction-edit',
    component: () => import('./views/TransactionFormView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'finance-transactions.create',
      title: 'Ubah Transaksi Kas',
      breadcrumbs: [
        { title: 'Kas & Bank', href: '#' },
        { title: 'Kas Harian', href: '/transactions' },
        { title: 'Ubah Transaksi' },
      ],
    },
  },
  {
    path: 'approvals',
    name: 'finance-approvals',
    component: () => import('./views/ApprovalsView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'finance-transactions.approve',
      title: 'Persetujuan Keluar',
      breadcrumbs: [
        { title: 'Kas & Bank', href: '#' },
        { title: 'Persetujuan Keluar' },
      ],
    },
  },
]
