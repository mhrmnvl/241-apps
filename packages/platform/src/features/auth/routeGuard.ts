import type {
  RouteLocationNormalized,
  RouteLocationRaw,
  Router,
} from 'vue-router'
import { authSessionService } from './services/authSessionService'
import { useAuthStore } from './stores/authStore'

type GuardedRoute = Pick<RouteLocationNormalized, 'path' | 'meta'> &
  Partial<Pick<RouteLocationNormalized, 'fullPath' | 'redirectedFrom'>> & {
    name?: RouteLocationNormalized['name'] | null
  }

interface RouteGuardOptions {
  home: (permissions: readonly string[]) => RouteLocationRaw
  permissionsFor?: (permissions: readonly string[]) => readonly string[]
  before?: (
    to: GuardedRoute,
    permissions: readonly string[],
  ) => RouteLocationRaw | true | undefined
}

function restoredUser() {
  const store = useAuthStore()
  if (!store.user) {
    const user = authSessionService.hydrateUser()
    if (user) store.setUser(user)
  }
  return store.user
}

function isAllowed(meta: GuardedRoute['meta'], held: readonly string[]) {
  if (meta.requiredPermission) return held.includes(meta.requiredPermission)
  const anyOf = meta.requiredAnyPermission
  return !anyOf?.length || anyOf.some((code) => held.includes(code))
}

function isSamePlace(target: RouteLocationRaw, to: GuardedRoute): boolean {
  if (typeof target === 'string') return target === to.path
  if ('path' in target) return target.path === to.path
  return 'name' in target && target.name === to.name
}

export function createRouteGuard({
  home,
  permissionsFor = (permissions) => permissions,
  before,
}: RouteGuardOptions) {
  return (to: GuardedRoute): RouteLocationRaw | true => {
    const user = restoredUser()
    const permissions = permissionsFor(user?.permissions ?? [])

    const early = before?.(to, permissions)
    if (early !== undefined) return early

    const { requiresAuth, guestOnly, requiredPermission } = to.meta
    const needsPermission =
      Boolean(requiredPermission) ||
      Boolean(to.meta.requiredAnyPermission?.length)
    if (!user) {
      if (!requiresAuth && !needsPermission) return true
      const { fullPath } = to.redirectedFrom ?? to
      return { name: 'login', query: { redirect: fullPath } }
    }
    if (guestOnly) return home(permissions)
    if (isAllowed(to.meta, permissions)) return true

    const target = home(permissions)
    return isSamePlace(target, to) ? { path: '/profile' } : target
  }
}

export function installRouteTitle(
  router: Router,
  format?: (title: string | null) => string,
): void {
  router.afterEach((to) => {
    const title = to.meta.title ?? null
    if (format) document.title = format(title)
    else if (title !== null) document.title = title
  })
}
