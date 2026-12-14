import type { RouteRecordRaw } from 'vue-router'

export const examScoreRoutes: RouteRecordRaw[] = [
  {
    path: '/exam-score',
    name: 'ExamScores',
    component: () => import('./views/ScoreListView.vue'),
    meta: {
      title: 'Nilai Ujian',
      requiresAuth: true,
      requiredPermission: 'exam-scores.read',
      breadcrumbs: [
        { title: 'Penilaian', href: '#' },
        { title: 'Ujian', href: '#' },
        { title: 'Nilai Ujian', href: '/exam-score' },
      ],
    },
  },
]
