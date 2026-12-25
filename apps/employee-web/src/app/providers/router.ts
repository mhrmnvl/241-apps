import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteRecordRaw } from 'vue-router'
import {
  createRouteGuard,
  installRouteTitle,
  ssoAuthRoutes,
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
import { appShellRoute, notFoundRoute } from '@mts241alikhlash/platform/layout'

export function landingPath(_permissions: readonly string[]): string {
  return '/dashboard'
}

export const routes: RouteRecordRaw[] = [
  {
    path: '/',
    redirect: '/dashboard',
  },
  ...ssoAuthRoutes,
  ...kioskRoutes,
  appShellRoute([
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
  ]),
  notFoundRoute,
]

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes,
})

export const employeeRouteGuard = createRouteGuard({
  home: (permissions) => ({ path: landingPath(permissions) }),
})

router.beforeEach(employeeRouteGuard)

installRouteTitle(router)

export default router
