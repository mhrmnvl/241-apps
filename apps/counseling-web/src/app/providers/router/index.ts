import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteLocationNormalized, RouteRecordRaw } from 'vue-router'
import {
  authSessionService,
  ssoAuthRoutes,
  useAuthStore,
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

export const appLayout = () => import('@/layouts/AppLayout.vue')

export const routes: RouteRecordRaw[] = [
  {
    path: '/',
    component: appLayout,
    children: [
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
    ],
  },
  ...ssoAuthRoutes,
  {
    path: '/403',
    name: 'forbidden',
    component: () => import('@/layouts/ForbiddenPage.vue'),
    meta: { title: 'Akses Ditolak' },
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

export function counselingRouteGuard(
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

router.beforeEach(counselingRouteGuard)

router.afterEach((to) => {
  const title = to.meta.title
  if (typeof title === 'string') document.title = title
})

export default router
