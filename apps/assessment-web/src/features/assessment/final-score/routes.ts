import type { RouteRecordRaw } from 'vue-router'

export const finalScoreRoutes: RouteRecordRaw[] = [
  {
    path: '/report-card/final-scores',
    name: 'final-scores',
    component: () => import('./views/FinalScoreView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'student-scores.read',
      title: 'Nilai Akhir',
      breadcrumbs: [{ title: 'Rapor', href: '#' }, { title: 'Nilai Akhir' }],
    },
  },
]
