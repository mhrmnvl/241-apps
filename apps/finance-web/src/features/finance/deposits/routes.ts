import type { RouteRecordRaw } from 'vue-router'

export const depositsRoutes: RouteRecordRaw[] = [
  {
    path: 'deposits',
    name: 'finance-deposits',
    component: () => import('./views/DepositsView.vue'),
    meta: {
      requiresAuth: true,
      requiredAnyPermission: [
        'finance-payments.create',
        'finance-transactions.approve',
      ],
      title: 'Setor Bendahara',
      breadcrumbs: [
        { title: 'Tagihan & Tabungan', href: '#' },
        { title: 'Setor Bendahara' },
      ],
    },
  },
]
