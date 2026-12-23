import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteRecordRaw } from 'vue-router'
import {
  createRouteGuard,
  installRouteTitle,
  ssoAuthRoutes,
} from '@mts241alikhlash/platform/auth'
import { profileRoutes } from '@mts241alikhlash/platform/profile'
import { auditLogsRoutes } from '@/features/audit-log'
import { bloodTypeRoutes } from '@/features/blood-type'
import { dashboardRoutes } from '@/features/dashboard'
import { fileRoutes } from '@/features/file'
import { permissionsRoutes } from '@/features/permission'
import { religionRoutes } from '@/features/religion'
import { rolesRoutes } from '@/features/role'
import { schoolUnitRoutes } from '@/features/school-unit'
import { schoolUnitTypeRoutes } from '@/features/school-unit-type'
import { userRoleRoutes } from '@/features/user-role'
import { appShellRoute, notFoundRoute } from '@mts241alikhlash/platform/layout'

const HOME = '/dashboard'

export const routes: RouteRecordRaw[] = [
  {
    path: '/',
    redirect: HOME,
  },
  ...ssoAuthRoutes,
  appShellRoute([
    ...dashboardRoutes,
    ...userRoleRoutes,
    ...rolesRoutes,
    ...permissionsRoutes,
    ...schoolUnitRoutes,
    ...schoolUnitTypeRoutes,
    ...religionRoutes,
    ...bloodTypeRoutes,
    ...fileRoutes,
    ...auditLogsRoutes,
    ...profileRoutes,
  ]),
  notFoundRoute,
]

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes,
})

export const adminRouteGuard = createRouteGuard({
  home: () => ({ path: HOME }),
})

router.beforeEach(adminRouteGuard)

installRouteTitle(router)

export default router
