import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteLocationNormalized, RouteRecordRaw } from 'vue-router'
import {
  authSessionService,
  ssoAuthRoutes,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import { profileRoutes } from '@mts241alikhlash/platform/profile'
import { catalogRoutes } from '@/features/library/catalog/routes'
import { circulationRoutes } from '@/features/library/circulation/routes'
import { clearanceRoutes } from '@/features/library/clearance/routes'
import { dashboardRoutes } from '@/features/library/dashboard/routes'
import { finesRoutes } from '@/features/library/fines/routes'
import { meRoutes } from '@/features/library/me/routes'
import { policyRoutes } from '@/features/library/policy/routes'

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

export const appLayout = () => import('@/layouts/AppLayout.vue')

export const routes: RouteRecordRaw[] = [
  {
    path: '/',
    component: appLayout,
    children: [
      ...dashboardRoutes,
      ...meRoutes,
      ...catalogRoutes,
      ...circulationRoutes,
      ...finesRoutes,
      ...clearanceRoutes,
      ...policyRoutes,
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

export function libraryRouteGuard(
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

router.beforeEach(libraryRouteGuard)

router.afterEach((to) => {
  const title = to.meta.title
  if (typeof title === 'string') document.title = title
})

export default router
