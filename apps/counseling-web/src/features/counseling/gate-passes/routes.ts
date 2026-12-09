import type { RouteRecordRaw } from 'vue-router'

export const gatePassesRoutes: RouteRecordRaw[] = [
  {
    path: 'gate-passes',
    name: 'counseling-gate-passes',
    component: () => import('./views/GatePassesView.vue'),
    meta: {
      title: 'Izin Keluar-Masuk · 241 BK & Kesantrian',
      requiresAuth: true,
      requiredPermission: 'counseling-gate-passes.read',
      breadcrumbs: [{ title: 'Izin Keluar-Masuk' }],
    },
  },
]
