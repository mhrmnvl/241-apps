import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteRecordRaw } from 'vue-router'
import {
  createRouteGuard,
  installRouteTitle,
  ssoAuthRoutes,
} from '@mts241alikhlash/platform/auth'
import { profileRoutes } from '@mts241alikhlash/platform/profile'
import { academicCalendarRoutes } from '@/features/academic/academic-calendar'
import { academicCalendarTypeRoutes } from '@/features/academic/academic-calendar-type'
import { academicInfoRoutes } from '@/features/academic/academic-info'
import { academicSettingRoutes } from '@/features/academic/academic-setting'
import { academicYearRoutes } from '@/features/academic/academic-year'
import { academicYearSetupRoutes } from '@/features/academic/academic-year-setup'
import { achievementRoutes } from '@/features/academic/achievement'
import { classroomRoutes } from '@/features/academic/classroom'
import { curriculumRoutes } from '@/features/academic/curriculum'
import { curriculumSubjectRoutes } from '@/features/academic/curriculum-subject'
import { extracurricularRoutes } from '@/features/academic/extracurricular'
import { gradeRoutes } from '@/features/academic/grade'
import { lessonRoutes } from '@/features/academic/lesson'
import { parentRoutes } from '@/features/academic/parent'
import { referenceListRoutes } from '@/features/academic/reference-list'
import { scheduleRoutes } from '@/features/academic/schedule'
import { semesterRoutes } from '@/features/academic/semester'
import { semesterTypeRoutes } from '@/features/academic/semester-type'
import { studentRoutes } from '@/features/academic/student'
import { studentGraduationRoutes } from '@/features/academic/student-graduation'
import { studentParentRoutes } from '@/features/academic/student-parent'
import { subjectRoutes } from '@/features/academic/subject'
import { teachingAssignmentRoutes } from '@/features/academic/teaching-assignment'
import { timeSlotRoutes } from '@/features/academic/time-slot'
import { appShellRoute, notFoundRoute } from '@mts241alikhlash/platform/layout'

export function landingPath(permissions: readonly string[]): string {
  if (permissions.includes('academic-calendars.read')) return '/academic/info'
  if (permissions.includes('students.read')) return '/student'
  if (permissions.includes('classrooms.read')) return '/academic/classroom'
  if (permissions.includes('extracurriculars.read')) {
    return '/student/extracurricular'
  }
  if (permissions.includes('achievements.read')) return '/student/achievement'
  if (permissions.includes('schedules.read-own')) return '/academic/my/schedule'
  if (permissions.includes('classrooms.read-own')) {
    return '/academic/my/classroom'
  }
  return '/profile'
}

export const routes: RouteRecordRaw[] = [
  appShellRoute([
    {
      path: '',
      redirect: '/academic/info',
    },
    ...academicInfoRoutes,
    ...academicYearRoutes,
    ...academicYearSetupRoutes,
    ...semesterRoutes,
    ...academicCalendarRoutes,
    ...gradeRoutes,
    ...classroomRoutes,
    ...curriculumRoutes,
    ...curriculumSubjectRoutes,
    ...subjectRoutes,
    ...teachingAssignmentRoutes,
    ...timeSlotRoutes,
    ...lessonRoutes,
    ...scheduleRoutes,
    ...studentRoutes,
    ...parentRoutes,
    ...studentParentRoutes,
    ...studentGraduationRoutes,
    ...extracurricularRoutes,
    ...achievementRoutes,
    ...academicSettingRoutes,
    ...academicCalendarTypeRoutes,
    ...semesterTypeRoutes,
    ...referenceListRoutes,
    ...profileRoutes,
  ]),
  ...ssoAuthRoutes,
  notFoundRoute,
]

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes,
})

export const academicRouteGuard = createRouteGuard({
  home: (permissions) => ({ path: landingPath(permissions) }),
})

router.beforeEach(academicRouteGuard)

installRouteTitle(router)

export default router
