import type { RouteRecordRaw } from 'vue-router'

export const accountRoutes: RouteRecordRaw[] = [
  {
    path: '/login',
    name: 'account-login',
    component: () => import('./views/AccountLoginView.vue'),
    meta: { title: 'Masuk' },
  },
]
