// @vitest-environment happy-dom
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import type { RouteLocationNormalized } from 'vue-router'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  authSessionService,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import router, {
  adminLandingPath,
  appLayout,
  portalRouteGuard,
  publicLayout,
  routes,
} from './router'
import { portalScrollBehavior } from './scrollBehavior'

const createTestRouter = () =>
  createRouter({ history: createMemoryHistory(), routes })

describe('portal router, adminLandingPath, and guards', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
    vi.spyOn(authSessionService, 'hydrateUser').mockReturnValue(null)
  })

  it('resolves root / through publicLayout, /profile through appLayout, and unknown paths to not-found', () => {
    const instance = createTestRouter()

    const home = instance.resolve('/')
    expect(home.name).toBe('portal-home')
    expect(home.matched[0]?.components?.default).toBe(publicLayout)
    expect(home.meta.requiresAuth).toBeFalsy()

    const profile = instance.resolve('/profile')
    expect(profile.name).not.toBe('not-found')
    expect(profile.matched[0]?.components?.default).toBe(appLayout)
    expect(profile.meta.requiresAuth).toBe(true)

    const login = instance.resolve({ name: 'login' })
    expect(login.meta.guestOnly).toBe(true)

    const dashboard = instance.resolve('/dashboard')
    expect(dashboard.name).toBe('dashboard')

    const missing = instance.resolve('/tidak-ada-sama-sekali/apa-pun')
    expect(missing.name).toBe('not-found')
  })

  it('computes adminLandingPath priority across portal permissions', () => {
    expect(adminLandingPath(['portal-posts.read'])).toBe('/admin/news')
    expect(adminLandingPath(['portal-posts.read', 'portal-agendas.read'])).toBe(
      '/admin/news',
    )
    expect(adminLandingPath(['portal-agendas.read'])).toBe('/admin/agenda')
    expect(adminLandingPath(['portal-albums.read'])).toBe('/admin/gallery')
    expect(adminLandingPath(['portal-settings.read'])).toBe('/admin/profile')
    expect(adminLandingPath(['portal-pages.read'])).toBe('/admin/pages')
    expect(adminLandingPath(['portal-categories.read'])).toBe(
      '/admin/categories',
    )
    expect(adminLandingPath(['portal-tags.read'])).toBe('/admin/tags')
    expect(adminLandingPath([])).toBe('/profile')
  })

  it('allows anonymous visitors onto public routes and redirects unauthenticated protected routes to login', () => {
    expect(portalRouteGuard(router.resolve('/'))).toBe(true)
    expect(portalRouteGuard(router.resolve('/profile'))).toEqual({
      name: 'login',
    })
    expect(
      portalRouteGuard({
        path: '/admin/news',
        meta: { requiresAuth: true, requiredPermission: 'portal-posts.read' },
      }),
    ).toEqual({ name: 'login' })
  })

  it('hydrates user from authSessionService when store is empty', () => {
    vi.spyOn(authSessionService, 'hydrateUser').mockReturnValue({
      id: 'editor-1',
      identifier: 'editor1',
      isActive: true,
      name: 'Editor Portal',
      roles: [],
      permissions: ['portal-posts.read'],
    })

    expect(
      portalRouteGuard({
        path: '/admin/news',
        meta: { requiresAuth: true, requiredPermission: 'portal-posts.read' },
      }),
    ).toBe(true)
    expect(useAuthStore().user?.id).toBe('editor-1')
  })

  it('redirects authenticated guestOnly navigation and unauthorized permission routes to portal-home', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'agenda-editor',
      identifier: 'agenda1',
      isActive: true,
      name: 'Staf Agenda',
      roles: [],
      permissions: ['portal-agendas.read'],
    })

    expect(portalRouteGuard(router.resolve({ name: 'login' }))).toEqual({
      name: 'portal-home',
    })

    expect(
      portalRouteGuard({
        path: '/admin/news',
        meta: { requiresAuth: true, requiredPermission: 'portal-posts.read' },
      }),
    ).toEqual({ name: 'portal-home' })

    expect(
      portalRouteGuard({
        path: '/admin/agenda',
        meta: {
          requiresAuth: true,
          requiredAnyPermission: ['portal-posts.read', 'portal-agendas.read'],
        },
      }),
    ).toBe(true)

    expect(
      portalRouteGuard({
        path: '/admin/settings',
        meta: {
          requiresAuth: true,
          requiredAnyPermission: ['portal-settings.read'],
        },
      }),
    ).toEqual({ name: 'portal-home' })
  })
})

describe('portalScrollBehavior', () => {
  afterEach(() => {
    vi.restoreAllMocks()
    vi.unstubAllGlobals()
    vi.useRealTimers()
  })

  it('returns savedPosition when available', async () => {
    const fakeRoute = { hash: '#kurikulum' } as RouteLocationNormalized
    const saved = { left: 0, top: 240 }
    expect(await portalScrollBehavior(fakeRoute, fakeRoute, saved)).toEqual(
      saved,
    )
  })

  it('scrolls to hash target with header offset and respects prefers-reduced-motion', async () => {
    vi.stubGlobal('window', {
      matchMedia: vi.fn().mockReturnValue({ matches: false }),
    })
    vi.stubGlobal('document', {
      querySelector: vi.fn().mockReturnValue({}),
    })

    const fakeRoute = { hash: '#kurikulum' } as RouteLocationNormalized
    expect(await portalScrollBehavior(fakeRoute, fakeRoute, null)).toEqual({
      el: '#kurikulum',
      behavior: 'smooth',
      top: 80,
    })

    vi.stubGlobal('window', {
      matchMedia: vi.fn().mockReturnValue({ matches: true }),
    })
    expect(await portalScrollBehavior(fakeRoute, fakeRoute, null)).toEqual({
      el: '#kurikulum',
      behavior: 'auto',
      top: 80,
    })

    const plainRoute = { hash: '' } as RouteLocationNormalized
    expect(await portalScrollBehavior(plainRoute, plainRoute, null)).toEqual({
      top: 0,
    })
  })

  it('waits briefly for async hash element and ignores malformed selectors', async () => {
    vi.useFakeTimers()
    vi.stubGlobal('window', {
      matchMedia: vi.fn().mockReturnValue({ matches: false }),
    })
    let ready = false
    vi.stubGlobal('document', {
      querySelector: vi.fn(() => (ready ? {} : null)),
    })

    const fakeRoute = { hash: '#kontak' } as RouteLocationNormalized
    const pending = portalScrollBehavior(fakeRoute, fakeRoute, null)
    ready = true
    await vi.advanceTimersByTimeAsync(60)
    expect(await pending).toEqual({
      el: '#kontak',
      behavior: 'smooth',
      top: 80,
    })

    vi.useRealTimers()
    vi.stubGlobal('document', {
      querySelector: vi.fn((selector: string) => {
        throw new DOMException(`Invalid selector: ${selector}`, 'SyntaxError')
      }),
    })

    for (const hash of ['#123', '#[bad']) {
      const route = { hash } as RouteLocationNormalized
      await expect(portalScrollBehavior(route, route, null)).resolves.toEqual({
        top: 0,
      })
    }
  })
})
