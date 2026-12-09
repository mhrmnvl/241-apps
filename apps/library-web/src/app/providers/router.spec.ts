// @vitest-environment happy-dom
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import {
  authSessionService,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import { menuSections } from '@/config/menuConfig'
import router, { landingPath, libraryRouteGuard } from './router'

describe('library router landingPath and guards', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
    vi.spyOn(authSessionService, 'hydrateUser').mockReturnValue(null)
  })

  it('routes dashboard readers to root', () => {
    expect(landingPath(['library-dashboards.read'])).toBe('/')
  })

  it('routes circulation managers without dashboard to /circulation', () => {
    expect(landingPath(['library-loans.manage', 'library-loans.read'])).toBe(
      '/circulation',
    )
  })

  it('routes students and employees to /my-library', () => {
    expect(
      landingPath(['library-catalog.read', 'library-loans.read-own']),
    ).toBe('/my-library')
  })

  it('routes catalog-manage-only users to /categories and users without perms to /profile', () => {
    expect(landingPath(['library-catalog.manage'])).toBe('/categories')
    expect(landingPath(['library-catalog.read'])).toBe('/catalog')
    expect(landingPath([])).toBe('/profile')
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
    expect(libraryRouteGuard(router.resolve('/catalog'))).toEqual({
      name: 'login',
    })
  })

  it('redirects authenticated guestOnly navigation to landingPath', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'user-1',
      identifier: 'santri1',
      isActive: true,
      name: 'Santri',
      roles: ['STUDENT'],
      permissions: ['library-catalog.read', 'library-loans.read-own'],
    })

    expect(libraryRouteGuard(router.resolve({ name: 'login' }))).toEqual({
      path: '/my-library',
    })
  })

  it('redirects missing requiredPermission to landingPath without looping', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'user-2',
      identifier: 'santri2',
      isActive: true,
      name: 'Santri',
      roles: ['STUDENT'],
      permissions: ['library-catalog.read', 'library-loans.read-own'],
    })

    expect(libraryRouteGuard(router.resolve('/policies'))).toEqual({
      path: '/my-library',
    })

    store.setUser({
      id: 'user-3',
      identifier: 'guest',
      isActive: true,
      name: 'Tamu',
      roles: [],
      permissions: [],
    })

    expect(libraryRouteGuard(router.resolve('/policies'))).toEqual({
      path: '/profile',
    })
  })
})
