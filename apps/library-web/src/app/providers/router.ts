import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteRecordRaw } from 'vue-router'
import {
  createRouteGuard,
  installRouteTitle,
  ssoAuthRoutes,
} from '@mts241alikhlash/platform/auth'
import { profileRoutes } from '@mts241alikhlash/platform/profile'
import { catalogRoutes } from '@/features/library/catalog/routes'
import { circulationRoutes } from '@/features/library/circulation/routes'
import { clearanceRoutes } from '@/features/library/clearance/routes'
import { dashboardRoutes } from '@/features/library/dashboard/routes'
import { finesRoutes } from '@/features/library/fines/routes'
import { meRoutes } from '@/features/library/me/routes'
import { policyRoutes } from '@/features/library/policy/routes'
import { appShellRoute, notFoundRoute } from '@mts241alikhlash/platform/layout'

export function landingPath(permissions: readonly string[]): string {
  if (permissions.includes('library-dashboards.read')) return '/'
  if (permissions.includes('library-loans.manage')) return '/circulation'
  if (permissions.includes('library-loans.read')) return '/loans'
  if (permissions.includes('library-loans.read-own')) return '/my-library'
  if (permissions.includes('library-catalog.read')) return '/catalog'
  if (permissions.includes('library-catalog.manage')) return '/categories'
  if (permissions.includes('library-fines.read')) return '/fines'
  if (permissions.includes('library-clearance.read')) return '/clearance'
  if (permissions.includes('library-policies.read')) return '/policies'
  return '/profile'
}

export const routes: RouteRecordRaw[] = [
  appShellRoute([
    ...dashboardRoutes,
    ...meRoutes,
    ...catalogRoutes,
    ...circulationRoutes,
    ...finesRoutes,
    ...clearanceRoutes,
    ...policyRoutes,
    ...profileRoutes,
  ]),
  ...ssoAuthRoutes,
  notFoundRoute,
]

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes,
})

export const libraryRouteGuard = createRouteGuard({
  home: (permissions) => ({ path: landingPath(permissions) }),
})

router.beforeEach(libraryRouteGuard)

installRouteTitle(router)

export default router
