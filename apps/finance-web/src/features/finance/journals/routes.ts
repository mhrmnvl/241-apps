import type { RouteRecordRaw } from 'vue-router'

export const journalsRoutes: RouteRecordRaw[] = [
  {
    path: 'journals',
    name: 'finance-journals',
    component: () => import('./views/JournalsView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'finance-journals.manage',
      title: 'Jurnal & Penyesuaian',
      breadcrumbs: [
        { title: 'Akuntansi & Laporan', href: '#' },
        { title: 'Jurnal & Penyesuaian' },
      ],
    },
  },
]
