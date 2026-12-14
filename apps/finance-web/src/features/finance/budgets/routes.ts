import type { RouteRecordRaw } from 'vue-router'

export const budgetsRoutes: RouteRecordRaw[] = [
  {
    path: 'budgets',
    name: 'finance-budgets',
    component: () => import('./views/BudgetsView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'finance-budgets.read',
      title: 'Anggaran RAPBM',
      breadcrumbs: [
        { title: 'Akuntansi & Laporan', href: '#' },
        { title: 'Anggaran RAPBM' },
      ],
    },
  },
  {
    path: 'budgets/:id',
    name: 'finance-budget-detail',
    component: () => import('./views/BudgetDetailView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'finance-budgets.read',
      title: 'Detail Anggaran RAPBM',
      breadcrumbs: [
        { title: 'Akuntansi & Laporan', href: '#' },
        { title: 'Anggaran RAPBM', href: '/budgets' },
        { title: 'Detail & Realisasi' },
      ],
    },
  },
]
