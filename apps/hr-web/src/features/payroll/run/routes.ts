import type { RouteRecordRaw } from 'vue-router'

export const payrollRunRoutes: RouteRecordRaw[] = [
  {
    path: '/payroll/runs',
    name: 'PayrollRuns',
    component: () => import('./views/PayrollRunListView.vue'),
    meta: {
      requiresAuth: true,
      title: 'Perhitungan Gaji',
      requiredPermission: 'payroll-runs.read',
      breadcrumbs: [
        { title: 'Beranda', href: '/dashboard' },
        { title: 'Perhitungan Gaji' },
      ],
    },
  },
  {
    path: '/payroll/runs/:id',
    name: 'PayrollRunDetail',
    component: () => import('./views/PayrollRunDetailView.vue'),
    meta: {
      requiresAuth: true,
      title: 'Detail Perhitungan Gaji',
      requiredPermission: 'payroll-runs.read',
      breadcrumbs: [
        { title: 'Beranda', href: '/dashboard' },
        { title: 'Perhitungan Gaji', href: '/payroll/runs' },
        { title: 'Detail' },
      ],
    },
  },
]
