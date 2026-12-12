// @vitest-environment happy-dom
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import {
  authSessionService,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import { menuSections } from '@/config/menuConfig'
import router, { inventoryRouteGuard, landingPath } from './router'

describe('inventory router landingPath and guards', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
    vi.spyOn(authSessionService, 'hydrateUser').mockReturnValue(null)
  })

  it('redirects root path to /dashboard', () => {
    const resolved = router.resolve('/')
    expect(
      resolved.matched.some((record) => record.redirect === '/dashboard'),
    ).toBe(true)
    expect(router.resolve('/dashboard').name).toBe('dashboard')
  })

  it('computes landingPath based on permissions', () => {
    expect(landingPath(['inventory-assets.read'])).toBe('/dashboard')
    expect(landingPath(['inventory-loans.read'])).toBe('/dashboard')
    expect(landingPath(['inventory-approvals.read'])).toBe('/dashboard')
    expect(landingPath(['inventory-reference-data.read'])).toBe('/categories')
    expect(landingPath([])).toBe('/profile')
    expect(landingPath(['unrelated.read'])).toBe('/profile')
  })

  it('redirects unauthenticated protected navigation to login', () => {
    expect(inventoryRouteGuard(router.resolve('/dashboard'))).toEqual({
      name: 'login',
    })
  })

  it('hydrates user from authSessionService when store is empty', () => {
    vi.spyOn(authSessionService, 'hydrateUser').mockReturnValue({
      id: 'user-1',
      identifier: 'staff1',
      isActive: true,
      name: 'Staf Inventaris',
      roles: [],
      permissions: ['inventory-assets.read'],
    })

    expect(inventoryRouteGuard(router.resolve('/dashboard'))).toBe(true)
  })

  it('redirects authenticated guestOnly navigation to landingPath', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'user-1',
      identifier: 'asset-reader',
      isActive: true,
      name: 'Petugas Aset',
      roles: [],
      permissions: ['inventory-assets.read'],
    })
    expect(inventoryRouteGuard(router.resolve({ name: 'login' }))).toEqual({
      path: '/dashboard',
    })

    store.setUser({
      id: 'user-2',
      identifier: 'ref-reader',
      isActive: true,
      name: 'Petugas Referensi',
      roles: [],
      permissions: ['inventory-reference-data.read'],
    })
    expect(inventoryRouteGuard(router.resolve({ name: 'login' }))).toEqual({
      path: '/categories',
    })

    store.setUser({
      id: 'user-3',
      identifier: 'guest',
      isActive: true,
      name: 'Pengguna Baru',
      roles: [],
      permissions: [],
    })
    expect(inventoryRouteGuard(router.resolve({ name: 'login' }))).toEqual({
      path: '/profile',
    })
  })

  it('redirects missing requiredPermission or requiredAnyPermission without looping', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'user-4',
      identifier: 'asset-only',
      isActive: true,
      name: 'Petugas Aset',
      roles: [],
      permissions: ['inventory-assets.read'],
    })

    expect(
      inventoryRouteGuard({
        path: '/workflows',
        meta: {
          requiresAuth: true,
          requiredPermission: 'inventory-approvals.read',
        },
      }),
    ).toEqual({ path: '/dashboard' })

    expect(
      inventoryRouteGuard({
        path: '/restricted',
        meta: {
          requiresAuth: true,
          requiredAnyPermission: [
            'inventory-loans.create',
            'inventory-approvals.update',
          ],
        },
      }),
    ).toEqual({ path: '/dashboard' })

    expect(
      inventoryRouteGuard({
        path: '/dashboard',
        meta: {
          requiresAuth: true,
          requiredPermission: 'inventory-approvals.create',
        },
      }),
    ).toEqual({ path: '/profile' })

    store.setUser({
      id: 'user-5',
      identifier: 'empty',
      isActive: true,
      name: 'Kosong',
      roles: [],
      permissions: [],
    })
    expect(
      inventoryRouteGuard({
        path: '/assets',
        meta: {
          requiresAuth: true,
          requiredPermission: 'inventory-assets.read',
        },
      }),
    ).toEqual({ path: '/profile' })
  })

  it('registers reference-data routes with inventory-reference-data.read permission', () => {
    const expected: [string, string][] = [
      ['/categories', 'inventory-categories'],
      ['/funding-sources', 'inventory-funding-sources'],
      ['/locations', 'inventory-locations'],
      ['/conditions', 'inventory-conditions'],
      ['/statuses', 'inventory-statuses'],
    ]
    for (const [path, name] of expected) {
      const resolved = router.resolve(path)
      expect(resolved.name).toBe(name)
      expect(resolved.meta.requiresAuth).toBe(true)
      expect(resolved.meta.requiredPermission).toBe(
        'inventory-reference-data.read',
      )
    }
  })

  it('registers asset routes with matching inventory-assets permissions', () => {
    const expected: [string, string, string][] = [
      ['/assets', 'inventory-assets', 'inventory-assets.read'],
      ['/assets/create', 'inventory-assets-create', 'inventory-assets.create'],
      [
        '/assets/asset-1/edit',
        'inventory-assets-edit',
        'inventory-assets.update',
      ],
      [
        '/assets/label-printing',
        'inventory-assets-label-printing',
        'inventory-assets.read',
      ],
    ]
    for (const [path, name, permission] of expected) {
      const resolved = router.resolve(path)
      expect(resolved.name).toBe(name)
      expect(resolved.meta.requiresAuth).toBe(true)
      expect(resolved.meta.requiredPermission).toBe(permission)
    }
  })

  it('registers circulation routes with matching inventory-loans permissions', () => {
    const expected: [string, string, string][] = [
      ['/loans', 'inventory-loans', 'inventory-loans.read'],
      ['/loans/create', 'inventory-loans-create', 'inventory-loans.create'],
      ['/history', 'inventory-history', 'inventory-loans.read'],
    ]
    for (const [path, name, permission] of expected) {
      const resolved = router.resolve(path)
      expect(resolved.name).toBe(name)
      expect(resolved.meta.requiresAuth).toBe(true)
      expect(resolved.meta.requiredPermission).toBe(permission)
    }
  })

  it('registers approval routes with inventory-approvals.read permission', () => {
    const expected: [string, string][] = [
      ['/approvals', 'inventory-approvals'],
      ['/workflows', 'inventory-workflows'],
    ]
    for (const [path, name] of expected) {
      const resolved = router.resolve(path)
      expect(resolved.name).toBe(name)
      expect(resolved.meta.requiresAuth).toBe(true)
      expect(resolved.meta.requiredPermission).toBe('inventory-approvals.read')
    }
  })

  it('resolves every menuConfig URL and enforces the complete 15-route permission matrix', () => {
    const menuUrls = menuSections.flatMap((section) =>
      section.items.flatMap((item) =>
        item.items ? item.items.map((sub) => sub.url) : [item.url],
      ),
    )
    for (const url of menuUrls) {
      expect(router.resolve(url).name, `missing route for ${url}`).not.toBe(
        'not-found',
      )
    }

    const matrix: [string, string, string | undefined][] = [
      ['/dashboard', 'dashboard', undefined],
      ['/assets', 'inventory-assets', 'inventory-assets.read'],
      ['/assets/create', 'inventory-assets-create', 'inventory-assets.create'],
      ['/assets/id-1/edit', 'inventory-assets-edit', 'inventory-assets.update'],
      [
        '/assets/label-printing',
        'inventory-assets-label-printing',
        'inventory-assets.read',
      ],
      ['/loans', 'inventory-loans', 'inventory-loans.read'],
      ['/loans/create', 'inventory-loans-create', 'inventory-loans.create'],
      ['/history', 'inventory-history', 'inventory-loans.read'],
      ['/approvals', 'inventory-approvals', 'inventory-approvals.read'],
      ['/workflows', 'inventory-workflows', 'inventory-approvals.read'],
      ['/categories', 'inventory-categories', 'inventory-reference-data.read'],
      [
        '/funding-sources',
        'inventory-funding-sources',
        'inventory-reference-data.read',
      ],
      ['/locations', 'inventory-locations', 'inventory-reference-data.read'],
      ['/conditions', 'inventory-conditions', 'inventory-reference-data.read'],
      ['/statuses', 'inventory-statuses', 'inventory-reference-data.read'],
    ]

    expect(matrix).toHaveLength(15)
    for (const [path, name, permission] of matrix) {
      const resolved = router.resolve(path)
      expect(resolved.name).toBe(name)
      expect(resolved.meta.requiresAuth).toBe(true)
      expect(resolved.meta.requiredPermission).toBe(permission)
      expect(typeof resolved.meta.title).toBe('string')
    }
  })
})
