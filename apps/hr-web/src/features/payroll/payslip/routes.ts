import type { RouteRecordRaw } from 'vue-router'

export const payslipRoutes: RouteRecordRaw[] = [
  {
    path: '/payroll/my-payslip',
    name: 'MyPayslip',
    component: () => import('./views/MyPayslipView.vue'),
    meta: {
      requiresAuth: true,
      title: 'Slip Gaji Saya',
      requiredPermission: 'payroll-payslips.read-own',
      breadcrumbs: [
        { title: 'Beranda', href: '/dashboard' },
        { title: 'Slip Gaji Saya' },
      ],
    },
  },
  {
    path: '/payroll/payslips/:id',
    name: 'PayslipDetail',
    component: () => import('./views/PayslipDetailView.vue'),
    meta: {
      requiresAuth: true,
      title: 'Detail Slip Gaji',
      requiredPermission: 'payroll-payslips.read',
      breadcrumbs: [
        { title: 'Beranda', href: '/dashboard' },
        { title: 'Perhitungan Gaji', href: '/payroll/runs' },
        { title: 'Slip Gaji' },
      ],
    },
  },
]
