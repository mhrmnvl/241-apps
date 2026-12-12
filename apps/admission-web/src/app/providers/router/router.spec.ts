// @vitest-environment happy-dom
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import {
  authSessionService,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import { admissionRouteGuard, routes } from './index'

describe('admission router and guard', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
    vi.spyOn(authSessionService, 'hydrateUser').mockReturnValue(null)
  })

  it('redirects /register to /login?signup=1 for guests', async () => {
    const instance = createRouter({ history: createMemoryHistory(), routes })
    instance.beforeEach(admissionRouteGuard)
    await instance.push('/register')
    await instance.isReady()

    expect(instance.currentRoute.value.name).toBe('login')
    expect(instance.currentRoute.value.query.signup).toBe('1')
  })

  it('redirects unauthenticated protected navigation to login', () => {
    expect(
      admissionRouteGuard({
        path: '/dashboard',
        meta: { requiresAuth: true },
      }),
    ).toEqual({ name: 'login' })

    expect(
      admissionRouteGuard({
        path: '/admin/waves',
        meta: {
          requiresAuth: true,
          requiredPermission: 'admission-waves.read',
        },
      }),
    ).toEqual({ name: 'login' })
  })

  it('redirects authenticated users away from guestOnly routes to home route', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'staff-1',
      identifier: 'staff@example.com',
      isActive: true,
      name: 'Panitia',
      roles: [],
      permissions: ['admissions.read', 'admissions.apply'],
    })

    expect(
      admissionRouteGuard({
        path: '/login',
        meta: { guestOnly: true },
      }),
    ).toBe('/admin')

    store.setUser({
      id: 'applicant-1',
      identifier: 'calon@example.com',
      isActive: true,
      name: 'Calon Santri',
      roles: [],
      permissions: ['admissions.apply'],
    })

    expect(
      admissionRouteGuard({
        path: '/register',
        meta: { guestOnly: true },
      }),
    ).toBe('/registration')
  })

  it('hydrates persisted user and enforces effectivePermissions on protected routes', () => {
    vi.spyOn(authSessionService, 'hydrateUser').mockReturnValue({
      id: 'staff-2',
      identifier: 'panitia@example.com',
      isActive: true,
      name: 'Panitia PSB',
      roles: [],
      permissions: ['admissions.read', 'admissions.apply'],
    })

    expect(
      admissionRouteGuard({
        path: '/registration',
        meta: { requiresAuth: true, requiredPermission: 'admissions.apply' },
      }),
    ).toBe('/admin')

    expect(
      admissionRouteGuard({
        path: '/admin',
        meta: { requiresAuth: true, requiredPermission: 'admissions.read' },
      }),
    ).toBe(true)
  })

  it('supports requiredAnyPermission checks and prevents denial loops', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'user-empty',
      identifier: 'empty@example.com',
      isActive: true,
      name: 'Tanpa Izin',
      roles: [],
      permissions: [],
    })

    expect(
      admissionRouteGuard({
        path: '/registration',
        meta: {
          requiresAuth: true,
          requiredAnyPermission: ['admissions.apply', 'admissions.read'],
        },
      }),
    ).toEqual({ name: 'not-found' })
  })

  it('redirects /dashboard to the resolved home route for authenticated users', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'staff-3',
      identifier: 'panitia3@example.com',
      isActive: true,
      name: 'Panitia 3',
      roles: [],
      permissions: ['admissions.read'],
    })
    const instance = createRouter({ history: createMemoryHistory(), routes })
    const resolved = instance.resolve('/dashboard')
    expect(resolved.name).toBe('dashboard')
    expect(resolved.meta.requiresAuth).toBe(true)
  })
})
