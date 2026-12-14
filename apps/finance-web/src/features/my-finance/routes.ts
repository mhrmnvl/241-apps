import type { RouteRecordRaw } from 'vue-router'

export const myFinanceRoutes: RouteRecordRaw[] = [
  {
    path: 'my-finance',
    name: 'finance-my-finance',
    component: () => import('./views/MyFinanceView.vue'),
    meta: {
      requiresAuth: true,
      requiredAnyPermission: [
        'finance-bills.read-own',
        'finance-savings.read-own',
      ],
      title: 'Keuangan Saya',
      breadcrumbs: [
        { title: 'Portal Santri', href: '#' },
        { title: 'Keuangan Saya' },
      ],
    },
  },
]
