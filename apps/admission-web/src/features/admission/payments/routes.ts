import type { RouteRecordRaw } from 'vue-router'

export const paymentRoutes: RouteRecordRaw[] = [
  {
    path: '/admin/payments',
    name: 'admin-payments',
    component: () => import('./views/PaymentListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admission-payments.read',
      title: 'Verifikasi Pembayaran',
      breadcrumbs: [
        { title: 'Admin PPDB', href: '/admin' },
        { title: 'Pembayaran', href: '/admin/payments' },
      ],
    },
  },
  {
    path: '/admin/payments/new',
    name: 'admin-payment-new',
    component: () => import('./views/AddPaymentView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admission-payments.create',
      title: 'Catat Pembayaran',
      breadcrumbs: [
        { title: 'Admin PPDB', href: '/admin' },
        { title: 'Pembayaran', href: '/admin/payments' },
        { title: 'Catat Pembayaran' },
      ],
    },
  },
]
