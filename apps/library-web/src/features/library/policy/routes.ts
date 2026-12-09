import type { RouteRecordRaw } from 'vue-router'

export const policyRoutes: RouteRecordRaw[] = [
  {
    path: 'policies',
    name: 'library-policies',
    component: () => import('./views/PoliciesView.vue'),
    meta: {
      title: 'Kebijakan Perpustakaan',
      requiresAuth: true,
      requiredPermission: 'library-policies.read',
      breadcrumbs: [{ title: 'Kebijakan' }],
    },
  },
]
