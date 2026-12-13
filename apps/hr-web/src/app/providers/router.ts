import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteLocationNormalized, RouteRecordRaw } from 'vue-router'
import {
  authSessionService,
  ssoAuthRoutes,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import { profileRoutes } from '@mts241alikhlash/platform/profile'
import { dashboardRoutes } from '@/features/dashboard/routes'
import { employeeRoutes } from '@/features/employee/employee/routes'
import { employmentTypeRoutes } from '@/features/employee/employment-type/routes'
import { positionRoutes } from '@/features/employee/position/routes'
import { positionCategoryRoutes } from '@/features/employee/position-category/routes'
import { salaryAssignmentRoutes } from '@/features/payroll/assignment/routes'
import { salaryComponentRoutes } from '@/features/payroll/component/routes'
import { payslipRoutes } from '@/features/payroll/payslip/routes'
import { payrollRunRoutes } from '@/features/payroll/run/routes'
import { credentialRoutes } from '@/features/presence/credential/routes'
import { presenceDeviceRoutes } from '@/features/presence/device/routes'
import { employeeAttendanceRoutes } from '@/features/presence/employee-attendance/routes'
import { kioskRoutes } from '@/features/presence/kiosk/routes'
import { leaveRoutes } from '@/features/presence/leave/routes'
import { leaveTypeRoutes } from '@/features/presence/leave-type/routes'
import { workPatternRoutes } from '@/features/presence/work-pattern/routes'

export function landingPath(_permissions: readonly string[]): string {
  return '/dashboard'
}

export const appLayout = () => import('@/layouts/AppLayout.vue')

export const routes: RouteRecordRaw[] = [
  {
    path: '/',
    redirect: '/dashboard',
  },
  ...ssoAuthRoutes,
  ...kioskRoutes,
  {
    path: '/',
    component: appLayout,
    children: [
      ...dashboardRoutes,
      ...employeeRoutes,
      ...positionRoutes,
      ...positionCategoryRoutes,
      ...employmentTypeRoutes,
      ...salaryComponentRoutes,
      ...salaryAssignmentRoutes,
      ...payrollRunRoutes,
      ...payslipRoutes,
      ...credentialRoutes,
      ...presenceDeviceRoutes,
      ...employeeAttendanceRoutes,
      ...leaveTypeRoutes,
      ...leaveRoutes,
      ...workPatternRoutes,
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

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes,
})

export function hrRouteGuard(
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

router.beforeEach(hrRouteGuard)

router.afterEach((to) => {
  const title = to.meta.title
  if (typeof title === 'string') document.title = title
})

export default router
