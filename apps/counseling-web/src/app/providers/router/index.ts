import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteRecordRaw } from 'vue-router'
import {
  createRouteGuard,
  installRouteTitle,
  ssoAuthRoutes,
} from '@mts241alikhlash/platform/auth'
import { profileRoutes } from '@mts241alikhlash/platform/profile'
import { activitiesRoutes } from '@/features/counseling/activities/routes'
import { casesRoutes } from '@/features/counseling/cases/routes'
import { dashboardRoutes } from '@/features/counseling/dashboard/routes'
import { ethicsRoutes } from '@/features/counseling/ethics/routes'
import { gatePassesRoutes } from '@/features/counseling/gate-passes/routes'
import { incidentsRoutes } from '@/features/counseling/incidents/routes'
import { letterSettingsRoutes } from '@/features/counseling/letter-settings/routes'
import { lettersRoutes } from '@/features/counseling/letters/routes'
import { studentProfileRoutes } from '@/features/counseling/students/routes'
import { appShellRoute, notFoundRoute } from '@mts241alikhlash/platform/layout'

export function landingPath(permissions: readonly string[]): string {
  if (permissions.includes('counseling-dashboard.read')) return '/'
  if (permissions.includes('counseling-incidents.read')) return '/incidents'
  if (permissions.includes('counseling-cases.read')) return '/cases'
  if (permissions.includes('counseling-gate-passes.read')) return '/gate-passes'
  if (permissions.includes('counseling-letters.read')) return '/letters'
  if (permissions.includes('counseling-activities.read')) return '/activities'
  if (permissions.includes('counseling-ethics.read')) return '/ethics'
  if (permissions.includes('counseling-letters.settings'))
    return '/letter-settings'
  return '/profile'
}

export const routes: RouteRecordRaw[] = [
  appShellRoute([
    ...dashboardRoutes,
    ...studentProfileRoutes,
    ...incidentsRoutes,
    ...casesRoutes,
    ...gatePassesRoutes,
    ...lettersRoutes,
    ...activitiesRoutes,
    ...ethicsRoutes,
    ...letterSettingsRoutes,
    ...profileRoutes,
  ]),
  ...ssoAuthRoutes,
  {
    path: '/403',
    name: 'forbidden',
    component: () => import('@/layouts/ForbiddenPage.vue'),
    meta: { title: 'Akses Ditolak' },
  },
  notFoundRoute,
]

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes,
})

export const counselingRouteGuard = createRouteGuard({
  home: (permissions) => ({ path: landingPath(permissions) }),
})

router.beforeEach(counselingRouteGuard)

installRouteTitle(router)

export default router
