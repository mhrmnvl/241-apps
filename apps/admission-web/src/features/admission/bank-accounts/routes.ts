import type { RouteRecordRaw } from 'vue-router'

export const bankAccountRoutes: RouteRecordRaw[] = [
  {
    path: '/admin/bank-accounts',
    name: 'admin-bank-accounts',
    component: () => import('./views/BankAccountListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admission-bank-accounts.read',
      title: 'Rekening Bank',
      breadcrumbs: [
        { title: 'Admin PPDB', href: '/admin' },
        { title: 'Rekening Bank', href: '/admin/bank-accounts' },
      ],
    },
  },
]
