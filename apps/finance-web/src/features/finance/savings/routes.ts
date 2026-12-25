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
      title: 'Tabungan Siswa',
      breadcrumbs: [
        { title: 'Tagihan & Tabungan', href: '#' },
        { title: 'Tabungan Siswa' },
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
      title: 'Detail Tabungan Siswa',
      breadcrumbs: [
        { title: 'Tagihan & Tabungan', href: '#' },
        { title: 'Tabungan Siswa', href: '/savings' },
        { title: 'Detail Tabungan Siswa' },
      ],
    },
  },
]
