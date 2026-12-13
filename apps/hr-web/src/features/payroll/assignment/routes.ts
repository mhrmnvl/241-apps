import type { RouteRecordRaw } from 'vue-router'

export const salaryAssignmentRoutes: RouteRecordRaw[] = [
  {
    path: '/payroll/employee-salaries',
    name: 'SalaryAssignments',
    component: () => import('./views/SalaryAssignmentView.vue'),
    meta: {
      requiresAuth: true,
      title: 'Gaji Pegawai',
      requiredPermission: 'payroll-salaries.read',
      breadcrumbs: [
        { title: 'Beranda', href: '/dashboard' },
        { title: 'Gaji Pegawai' },
      ],
    },
  },
]
