import type { RouteRecordRaw } from 'vue-router'
import { ssoAuthRoutes } from '@mts241alikhlash/platform/auth'
import { profileRoutes } from '@mts241alikhlash/platform/profile'
import { assessmentItemRoutes } from '@/features/assessment/assessment-item'
import { assessmentWeightRoutes } from '@/features/assessment/assessment-weight'
import { attendanceRoutes } from '@/features/assessment/attendance'
import { cocurricularRoutes } from '@/features/assessment/cocurricular'
import { extracurricularRoutes } from '@/features/assessment/extracurricular'
import { finalScoreRoutes } from '@/features/assessment/final-score'
import { homeroomRoutes } from '@/features/assessment/homeroom'
import { myDashboardRoutes } from '@/features/assessment/my-dashboard'
import { raporRoutes } from '@/features/assessment/rapor'
import { raporFormatRoutes } from '@/features/assessment/rapor-format'
import { rdmRoutes } from '@/features/assessment/rdm'
import { studentScoreRoutes } from '@/features/assessment/student-score'
import { teachingRoutes } from '@/features/assessment/teaching'
import { examScoreRoutes } from '@/features/exam-score'

export const routes: RouteRecordRaw[] = [
  {
    path: '/',
    redirect: '/dashboard',
  },
  ...ssoAuthRoutes,
  {
    path: '/',
    component: () => import('@/layouts/AppLayout.vue'),
    children: [
      ...myDashboardRoutes,
      ...teachingRoutes,
      ...assessmentItemRoutes,
      ...assessmentWeightRoutes,
      ...studentScoreRoutes,
      ...examScoreRoutes,
      ...attendanceRoutes,
      ...extracurricularRoutes,
      ...cocurricularRoutes,
      ...homeroomRoutes,
      ...finalScoreRoutes,
      ...raporFormatRoutes,
      ...raporRoutes,
      ...rdmRoutes,
      ...profileRoutes,
    ],
  },
  {
    path: '/:pathMatch(.*)*',
    name: 'not-found',
    component: () => import('@/layouts/NotFoundPage.vue'),
    meta: { title: 'Halaman Tidak Ditemukan' },
  },
]
