import type { RouteRecordRaw } from 'vue-router'

export const billsRoutes: RouteRecordRaw[] = [
  {
    path: 'bills',
    name: 'finance-bills',
    component: () => import('./views/BillsView.vue'),
    meta: {
      requiresAuth: true,
      requiredAnyPermission: [
        'finance-bills.create',
        'finance-bills.adjust',
        'finance-bills.void',
      ],
      title: 'Tagihan & Tunggakan',
      breadcrumbs: [
        { title: 'Tagihan & Tabungan', href: '#' },
        { title: 'Tagihan & Tunggakan' },
      ],
    },
  },
  {
    path: 'bills/:id',
    name: 'finance-bill-detail',
    component: () => import('./views/BillDetailView.vue'),
    meta: {
      requiresAuth: true,
      requiredAnyPermission: [
        'finance-bills.create',
        'finance-bills.adjust',
        'finance-bills.void',
      ],
      title: 'Detail Tagihan',
      breadcrumbs: [
        { title: 'Tagihan & Tabungan', href: '#' },
        { title: 'Tagihan & Tunggakan', href: '/bills' },
        { title: 'Detail Tagihan' },
      ],
    },
  },
]
