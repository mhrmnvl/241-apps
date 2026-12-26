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
import { persisReportRoutes } from '@/features/assessment/persis-report'
import { reportCardRoutes } from '@/features/assessment/report-card'
import { reportCardFormatRoutes } from '@/features/assessment/report-card-format'
import { rdmRoutes } from '@/features/assessment/rdm'
import { studentScoreRoutes } from '@/features/assessment/student-score'
import { teachingRoutes } from '@/features/assessment/teaching'
import { examScoreRoutes } from '@/features/exam-score'
import { appShellRoute, notFoundRoute } from '@mts241alikhlash/platform/layout'

export const routes: RouteRecordRaw[] = [
  {
    path: '/',
    redirect: '/dashboard',
  },
  ...ssoAuthRoutes,
  appShellRoute([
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
    ...reportCardFormatRoutes,
    ...reportCardRoutes,
    ...rdmRoutes,
    ...persisReportRoutes,
    ...profileRoutes,
  ]),
  notFoundRoute,
]
