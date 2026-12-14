import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteLocationNormalized, RouteRecordRaw } from 'vue-router'
import {
  authSessionService,
  ssoAuthRoutes,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import { profileRoutes } from '@mts241alikhlash/platform/profile'
import { academicCalendarRoutes } from '@/features/academic/academic-calendar'
import { academicCalendarTypeRoutes } from '@/features/academic/academic-calendar-type'
import { academicInfoRoutes } from '@/features/academic/academic-info'
import { academicSettingRoutes } from '@/features/academic/academic-setting'
import { academicYearRoutes } from '@/features/academic/academic-year'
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
import { subjectLayoutRoutes } from '@/features/academic/subject-layout'
import { teachingAssignmentRoutes } from '@/features/academic/teaching-assignment'
import { timeSlotRoutes } from '@/features/academic/time-slot'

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

export const appLayout = () => import('@/layouts/AppLayout.vue')

export const routes: RouteRecordRaw[] = [
  {
    path: '/',
    component: appLayout,
    children: [
      {
        path: '',
        redirect: '/academic/info',
      },
      ...academicInfoRoutes,
      ...academicYearRoutes,
      ...semesterRoutes,
      ...academicCalendarRoutes,
      ...gradeRoutes,
      ...classroomRoutes,
      ...curriculumRoutes,
      ...curriculumSubjectRoutes,
      ...subjectRoutes,
      ...subjectLayoutRoutes,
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
    ],
  },
  ...ssoAuthRoutes,
  {
    path: '/:pathMatch(.*)*',
    name: 'not-found',
    component: () => import('@/layouts/NotFoundPage.vue'),
    meta: { title: 'Halaman Tidak Ditemukan' },
  },
]

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes,
})

export function academicRouteGuard(
  to: Pick<RouteLocationNormalized, 'path' | 'meta'>,
) {
  const store = useAuthStore()
  if (!store.user) {
    const user = authSessionService.hydrateUser()
    if (user) store.setUser(user)
  }

  const hasSession = Boolean(store.user)

  if (to.meta.requiresAuth && !hasSession) {
    return { name: 'login' }
  }

  if (to.meta.guestOnly && hasSession) {
    return { path: landingPath(store.user?.permissions ?? []) }
  }

  const requiredPermission = to.meta.requiredPermission
  const requiredAnyPermission = to.meta.requiredAnyPermission
  if (requiredPermission || requiredAnyPermission?.length) {
    const user = store.user
    if (!user) return { name: 'login' }
    const userPermissions = user.permissions ?? []
    const allowed = requiredPermission
      ? userPermissions.includes(requiredPermission)
      : (requiredAnyPermission ?? []).some((code) =>
          userPermissions.includes(code),
        )

    if (!allowed) {
      const target = landingPath(userPermissions)
      return target === to.path ? { path: '/profile' } : { path: target }
    }
  }

  return true
}

router.beforeEach(academicRouteGuard)

router.afterEach((to) => {
  const title = to.meta.title
  if (typeof title === 'string') document.title = title
})

export default router
