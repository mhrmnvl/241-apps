import type { RouteRecordRaw } from 'vue-router'

export const integrationsRoutes: RouteRecordRaw[] = [
  {
    path: 'integrations',
    name: 'finance-integrations',
    component: () => import('./views/IntegrationsView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'finance-integrations.post',
      title: 'Tarik PPDB & Gaji',
      breadcrumbs: [
        { title: 'Akuntansi & Laporan', href: '#' },
        { title: 'Tarik PPDB & Gaji' },
      ],
    },
  },
]
