import type { RouteRecordRaw } from 'vue-router'

export const feeConfigsRoutes: RouteRecordRaw[] = [
  {
    path: 'fee-configs',
    name: 'finance-fee-configs',
    component: () => import('./views/FeeConfigsView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'finance-fee-configs.manage',
      title: 'Paket & Tarif',
      breadcrumbs: [
        { title: 'Pengaturan', href: '#' },
        { title: 'Paket & Tarif' },
      ],
    },
  },
]
