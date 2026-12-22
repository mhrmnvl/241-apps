import { createPinia, setActivePinia } from 'pinia'
import type { RouteLocationNormalizedLoaded, Router } from 'vue-router'
import { useAuthStore } from '../stores/authStore'

const START = '/__start/of/route/access'
const PARAMETER = /:\w+(\([^)]*\))?[?*+]?/g

export type RouteAccess = Record<string, Record<string, string>>

function samplePath(path: string): string {
  return path.replaceAll(PARAMETER, '1')
}

function requiredCodes(route: Pick<RouteLocationNormalizedLoaded, 'meta'>) {
  const { requiredPermission, requiredAnyPermission } = route.meta
  if (requiredPermission) return [requiredPermission]
  return requiredAnyPermission ?? []
}

function signIn(permissions: string[] | null) {
  setActivePinia(createPinia())
  window.localStorage.clear()
  if (!permissions) return
  useAuthStore().setUser({
    id: 'user-1',
    username: 'pengguna',
    isActive: true,
    roles: [],
    permissions,
  })
}

async function visit(
  router: Router,
  path: string,
  permissions: string[] | null,
): Promise<string> {
  signIn(null)
  await router.push(START)
  signIn(permissions)
  await router.push(path)
  const { fullPath, name } = router.currentRoute.value
  return `${String(name ?? '')} ${fullPath}`.trim()
}

export async function recordRouteAccess(router: Router): Promise<RouteAccess> {
  const records = router.getRoutes()
  for (const record of records) {
    if (record.components) {
      record.components = { default: { render: () => null } }
    }
  }

  const guarded = records
    .map(({ path }) => router.resolve(samplePath(path)))
    .filter(
      ({ meta }) =>
        meta.requiresAuth ||
        meta.guestOnly ||
        meta.requiredPermission ||
        meta.requiredAnyPermission,
    )
  const allCodes = [...new Set(guarded.flatMap(requiredCodes))].sort()

  const access: RouteAccess = {}
  for (const route of guarded) {
    const codes = requiredCodes(route)
    const unrelated = allCodes.find((code) => !codes.includes(code))
    const outcomes: Record<string, string> = {
      'no session': await visit(router, route.path, null),
      'no permission': await visit(router, route.path, []),
    }
    for (const code of codes) {
      outcomes[code] = await visit(router, route.path, [code])
    }
    outcomes[`unrelated ${unrelated ?? 'permission'}`] = await visit(
      router,
      route.path,
      [unrelated ?? 'unrelated.permission'],
    )
    access[route.path] = outcomes
  }
  return access
}
