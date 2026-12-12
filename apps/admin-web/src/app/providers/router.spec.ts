// @vitest-environment happy-dom
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import {
  authSessionService,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import { menuSections } from '@/config/menuConfig'
import router, { adminRouteGuard } from './router'

describe('admin router and guards', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
    vi.spyOn(authSessionService, 'hydrateUser').mockReturnValue(null)
  })

  it('resolves every menuConfig URL to a defined route instead of not-found', () => {
    const urls = menuSections.flatMap((section) =>
      section.items.flatMap((item) =>
        item.items ? item.items.map((sub) => sub.url) : [item.url],
      ),
    )
    for (const url of urls) {
      const resolved = router.resolve(url)
      expect(resolved.name, `missing route for ${url}`).not.toBe('not-found')
    }
  })

  it('redirects unauthenticated protected navigation to login', () => {
    expect(adminRouteGuard(router.resolve('/profile'))).toEqual({
      name: 'login',
    })
  })

  it('redirects authenticated guestOnly navigation to /dashboard', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'user-1',
      identifier: 'operator1',
      isActive: true,
      name: 'Operator',
      roles: [],
      permissions: ['users.read'],
    })

    expect(adminRouteGuard(router.resolve({ name: 'login' }))).toEqual({
      path: '/dashboard',
    })
  })

  it('enforces requiredPermission and requiredAnyPermission', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'user-2',
      identifier: 'staff1',
      isActive: true,
      name: 'Staf',
      roles: [],
      permissions: ['users.read'],
    })

    expect(
      adminRouteGuard({
        path: '/setting/role',
        meta: { requiresAuth: true, requiredPermission: 'roles.read' },
      }),
    ).toEqual({ path: '/dashboard' })

    expect(
      adminRouteGuard({
        path: '/school-unit/edit',
        meta: {
          requiresAuth: true,
          requiredAnyPermission: ['school-units.create', 'school-units.update'],
        },
      }),
    ).toEqual({ path: '/dashboard' })

    store.setUser({
      id: 'user-3',
      identifier: 'staff2',
      isActive: true,
      name: 'Staf 2',
      roles: [],
      permissions: ['school-units.create'],
    })

    expect(
      adminRouteGuard({
        path: '/school-unit/edit',
        meta: {
          requiresAuth: true,
          requiredAnyPermission: ['school-units.create', 'school-units.update'],
        },
      }),
    ).toBe(true)
  })
})
