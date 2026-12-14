import type { RouteRecordRaw } from 'vue-router'

export const settingsRoutes: RouteRecordRaw[] = [
  {
    path: 'settings/funds',
    name: 'finance-settings-funds',
    component: () => import('./views/FundsView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'finance-funds.manage',
      title: 'Pos & Kategori',
      breadcrumbs: [
        { title: 'Pengaturan', href: '#' },
        { title: 'Pos & Kategori' },
      ],
    },
  },
  {
    path: 'settings/accounts',
    name: 'finance-settings-accounts',
    component: () => import('./views/AccountsView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'finance-accounts.manage',
      title: 'Bagan Akun & Kas',
      breadcrumbs: [
        { title: 'Pengaturan', href: '#' },
        { title: 'Bagan Akun & Kas' },
      ],
    },
  },
  {
    path: 'settings/periods',
    name: 'finance-settings-periods',
    component: () => import('./views/PeriodsView.vue'),
    meta: {
      requiresAuth: true,
      requiredAnyPermission: [
        'finance-periods.close',
        'finance-periods.reopen',
        'finance-journals.manage',
      ],
      title: 'Periode & Saldo Awal',
      breadcrumbs: [
        { title: 'Pengaturan', href: '#' },
        { title: 'Periode & Saldo Awal' },
      ],
    },
  },
]
