import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteLocationNormalized, RouteRecordRaw } from 'vue-router'
import {
  authSessionService,
  ssoAuthRoutes,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import { profileRoutes } from '@mts241alikhlash/platform/profile'
import { approvalRoutes } from '@/features/inventory/approvals/routes'
import { assetRoutes } from '@/features/inventory/assets/routes'
import { circulationRoutes } from '@/features/inventory/circulation/routes'
import { dashboardRoutes } from '@/features/inventory/dashboard/routes'
import { referenceDataRoutes } from '@/features/inventory/reference-data/routes'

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

export const appLayout = () => import('@/layouts/AppLayout.vue')

export const routes: RouteRecordRaw[] = [
  {
    path: '/',
    component: appLayout,
    children: [
      ...dashboardRoutes,
      ...assetRoutes,
      ...circulationRoutes,
      ...approvalRoutes,
      ...referenceDataRoutes,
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

export function inventoryRouteGuard(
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

router.beforeEach(inventoryRouteGuard)

router.afterEach((to) => {
  const title = to.meta.title
  if (typeof title === 'string') document.title = title
})

export default router
