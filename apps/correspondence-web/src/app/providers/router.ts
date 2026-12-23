import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteRecordRaw } from 'vue-router'
import {
  createRouteGuard,
  installRouteTitle,
  ssoAuthRoutes,
} from '@mts241alikhlash/platform/auth'
import { profileRoutes } from '@mts241alikhlash/platform/profile'
import { dashboardRoutes } from '@/features/correspondence/dashboard/routes'
import { incomingRoutes } from '@/features/correspondence/incoming/routes'
import { myDispositionsRoutes } from '@/features/correspondence/my-dispositions/routes'
import { outgoingRoutes } from '@/features/correspondence/outgoing/routes'
import { settingsRoutes } from '@/features/correspondence/settings/routes'
import { templatesRoutes } from '@/features/correspondence/templates/routes'
import { appShellRoute, notFoundRoute } from '@mts241alikhlash/platform/layout'

export function landingPath(permissions: readonly string[]): string {
  if (
    permissions.includes('correspondence-letters.read') ||
    permissions.includes('correspondence-incoming.read') ||
    permissions.includes('correspondence-dispositions.read')
  ) {
    return '/'
  }
  if (permissions.includes('correspondence-dispositions.read-own')) {
    return '/my-dispositions'
  }
  if (permissions.includes('correspondence-categories.read')) {
    return '/templates'
  }
  if (permissions.includes('correspondence-settings.read')) {
    return '/settings'
  }
  return '/profile'
}

export const routes: RouteRecordRaw[] = [
  appShellRoute([
    ...dashboardRoutes,
    ...outgoingRoutes,
    ...incomingRoutes,
    ...myDispositionsRoutes,
    ...templatesRoutes,
    ...settingsRoutes,
    ...profileRoutes,
  ]),
  ...ssoAuthRoutes,
  notFoundRoute,
]

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes,
})

export const correspondenceRouteGuard = createRouteGuard({
  home: (permissions) => ({ path: landingPath(permissions) }),
})

router.beforeEach(correspondenceRouteGuard)

installRouteTitle(router)

export default router
