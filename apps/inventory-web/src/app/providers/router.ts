import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteRecordRaw } from 'vue-router'
import {
  createRouteGuard,
  installRouteTitle,
  ssoAuthRoutes,
} from '@mts241alikhlash/platform/auth'
import { profileRoutes } from '@mts241alikhlash/platform/profile'
import { approvalRoutes } from '@/features/inventory/approvals/routes'
import { assetRoutes } from '@/features/inventory/assets/routes'
import { circulationRoutes } from '@/features/inventory/circulation/routes'
import { dashboardRoutes } from '@/features/inventory/dashboard/routes'
import { referenceDataRoutes } from '@/features/inventory/reference-data/routes'
import { appShellRoute, notFoundRoute } from '@mts241alikhlash/platform/layout'

export function landingPath(permissions: readonly string[]): string {
  if (
    permissions.includes('inventory-assets.read') ||
    permissions.includes('inventory-loans.read') ||
    permissions.includes('inventory-approvals.read')
  ) {
    return '/dashboard'
  }
  if (permissions.includes('inventory-reference-data.read')) {
    return '/categories'
  }
  return '/profile'
}

export const routes: RouteRecordRaw[] = [
  appShellRoute([
    ...dashboardRoutes,
    ...assetRoutes,
    ...circulationRoutes,
    ...approvalRoutes,
    ...referenceDataRoutes,
    ...profileRoutes,
  ]),
  ...ssoAuthRoutes,
  notFoundRoute,
]

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes,
})

export const inventoryRouteGuard = createRouteGuard({
  home: (permissions) => ({ path: landingPath(permissions) }),
})

router.beforeEach(inventoryRouteGuard)

installRouteTitle(router)

export default router
