import type { RouteRecordRaw } from 'vue-router'

export const salaryComponentRoutes: RouteRecordRaw[] = [
  {
    path: '/payroll/components',
    name: 'SalaryComponents',
    component: () => import('./views/SalaryComponentView.vue'),
    meta: {
      requiresAuth: true,
      title: 'Komponen Gaji',
      requiredPermission: 'payroll-components.read',
      breadcrumbs: [
        { title: 'Beranda', href: '/dashboard' },
        { title: 'Komponen Gaji' },
      ],
    },
  },
]
