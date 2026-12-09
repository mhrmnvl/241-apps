import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteLocationNormalized, RouteRecordRaw } from 'vue-router'
import {
  authSessionService,
  ssoAuthRoutes,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import { profileRoutes } from '@mts241alikhlash/platform/profile'
import { dashboardRoutes } from '@/features/correspondence/dashboard/routes'
import { incomingRoutes } from '@/features/correspondence/incoming/routes'
import { myDispositionsRoutes } from '@/features/correspondence/my-dispositions/routes'
import { outgoingRoutes } from '@/features/correspondence/outgoing/routes'
import { settingsRoutes } from '@/features/correspondence/settings/routes'
import { templatesRoutes } from '@/features/correspondence/templates/routes'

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

export const appLayout = () => import('@/layouts/AppLayout.vue')

export const routes: RouteRecordRaw[] = [
  {
    path: '/',
    component: appLayout,
    children: [
      ...dashboardRoutes,
      ...outgoingRoutes,
      ...incomingRoutes,
      ...myDispositionsRoutes,
      ...templatesRoutes,
      ...settingsRoutes,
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

export function correspondenceRouteGuard(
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

router.beforeEach(correspondenceRouteGuard)

router.afterEach((to) => {
  const title = to.meta.title
  if (typeof title === 'string') document.title = title
})

export default router
