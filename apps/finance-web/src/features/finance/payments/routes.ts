import type { RouteRecordRaw } from 'vue-router'

export const paymentsRoutes: RouteRecordRaw[] = [
  {
    path: 'payments',
    name: 'finance-payments',
    component: () => import('./views/PaymentsView.vue'),
    meta: {
      requiresAuth: true,
      requiredAnyPermission: [
        'finance-payments.create',
        'finance-payments.void',
      ],
      title: 'Pembayaran Loket',
      breadcrumbs: [
        { title: 'Tagihan & Tabungan', href: '#' },
        { title: 'Pembayaran Loket' },
      ],
    },
  },
  {
    path: 'payments/new',
    name: 'finance-payments-new',
    component: () => import('./views/PaymentFormView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'finance-payments.create',
      title: 'Catat Pembayaran Loket',
      breadcrumbs: [
        { title: 'Tagihan & Tabungan', href: '#' },
        { title: 'Pembayaran Loket', href: '/payments' },
        { title: 'Tambah' },
      ],
    },
  },
]
