import type { RouteRecordRaw } from 'vue-router'

export const transfersRoutes: RouteRecordRaw[] = [
  {
    path: 'transfers',
    name: 'finance-transfers',
    component: () => import('./views/TransfersView.vue'),
    meta: {
      requiresAuth: true,
      requiredAnyPermission: [
        'finance-transactions.create',
        'finance-transactions.approve',
        'finance-fund-transfers.manage',
      ],
      title: 'Pindah Kas & Pos',
      breadcrumbs: [
        { title: 'Kas & Bank', href: '#' },
        { title: 'Pindah Kas & Pos' },
      ],
    },
  },
]
