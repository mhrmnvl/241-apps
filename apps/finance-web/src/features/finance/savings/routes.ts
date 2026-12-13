import type { RouteRecordRaw } from 'vue-router'

export const savingsRoutes: RouteRecordRaw[] = [
  {
    path: 'savings',
    name: 'finance-savings',
    component: () => import('./views/SavingsView.vue'),
    meta: {
      requiresAuth: true,
      requiredAnyPermission: [
        'finance-savings.transact',
        'finance-savings.void',
      ],
      title: 'Tabungan Santri',
      breadcrumbs: [
        { title: 'Tagihan & Tabungan', href: '#' },
        { title: 'Tabungan Santri' },
      ],
    },
  },
  {
    path: 'savings/:userId',
    name: 'finance-savings-detail',
    component: () => import('./views/StudentSavingsDetailView.vue'),
    meta: {
      requiresAuth: true,
      requiredAnyPermission: [
        'finance-savings.transact',
        'finance-savings.void',
      ],
      title: 'Detail Tabungan Santri',
      breadcrumbs: [
        { title: 'Tagihan & Tabungan', href: '#' },
        { title: 'Tabungan Santri', href: '/savings' },
        { title: 'Detail Tabungan Santri' },
      ],
    },
  },
]
