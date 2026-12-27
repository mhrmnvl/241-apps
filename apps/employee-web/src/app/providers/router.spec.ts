// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import type * as PlatformAuth from '@mts241alikhlash/platform/auth'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { employeeRouteGuard, landingPath } from '@/app/providers/router'

vi.mock('@mts241alikhlash/platform/auth', async (importOriginal) => {
  const actual = await importOriginal<typeof PlatformAuth>()
  return {
    ...actual,
    authSessionService: {
      ...actual.authSessionService,
      hydrateUser: vi.fn(() => null),
    },
  }
})

describe('employeeRouteGuard', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
  })

  it('allows unauthenticated access to public kiosk route', () => {
    const result = employeeRouteGuard({
      path: '/attendance/kiosk',
      meta: { requiresAuth: false, layout: 'blank' },
    })
    expect(result).toBe(true)
  })

  it('redirects unauthenticated users from protected route to login', () => {
    const result = employeeRouteGuard({
      path: '/dashboard',
      meta: { requiresAuth: true },
    })
    expect(result).toMatchObject({ name: 'login' })
  })

  it('blocks authenticated users lacking requiredPermission and redirects to landingPath', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'u-1',
      username: 'emp1',
      isActive: true,
      roles: [],
      permissions: ['presence-records.read-own'],
    })

    const result = employeeRouteGuard({
      path: '/contract-types',
      meta: { requiresAuth: true, requiredPermission: 'employment-types.read' },
    })
    expect(result).toEqual({ path: landingPath(['presence-records.read-own']) })
  })

  it('allows authenticated users holding requiredPermission', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'u-1',
      username: 'employee1',
      isActive: true,
      roles: [],
      permissions: ['employment-types.read'],
    })

    const result = employeeRouteGuard({
      path: '/contract-types',
      meta: { requiresAuth: true, requiredPermission: 'employment-types.read' },
    })
    expect(result).toBe(true)
  })
})
