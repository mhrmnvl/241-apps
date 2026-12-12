import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteLocationNormalized, RouteRecordRaw } from 'vue-router'
import {
  authSessionService,
  ssoAuthRoutes,
  useAuthStore,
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

const HOME = '/dashboard'

export const appLayout = () => import('@/layouts/AppLayout.vue')

export const routes: RouteRecordRaw[] = [
  {
    path: '/',
    redirect: HOME,
  },
  ...ssoAuthRoutes,
  {
    path: '/',
    component: appLayout,
    children: [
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
    ],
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

export function adminRouteGuard(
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
    return { path: HOME }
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
      return to.path === HOME ? { path: '/profile' } : { path: HOME }
    }
  }

  return true
}

router.beforeEach(adminRouteGuard)

router.afterEach((to) => {
  const title = to.meta.title
  if (typeof title === 'string') document.title = title
})

export default router
