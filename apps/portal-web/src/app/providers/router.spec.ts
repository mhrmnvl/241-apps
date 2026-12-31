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
  portalRouteGuard,
  redirectOldAddress,
  routes,
} from './router'
import { portalScrollBehavior } from './scrollBehavior'

const publicLayout = routes[0]?.component
const appLayout = routes.find(
  (route) => route !== routes[0] && route.path === '/' && route.children,
)?.component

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
    expect(instance.resolve('/explore/unknown').name).toBe('not-found')
  })

  it('resolves all public, admin, preview, and static page routes without :pageSlug shadowing', () => {
    const instance = createTestRouter()

    const publicCases: readonly [string, string][] = [
      ['/prayer-times', 'public-prayer-times'],
      ['/', 'portal-home'],
      ['/about', 'portal-about'],
      ['/students', 'portal-students'],
      ['/services', 'portal-services'],
      ['/activities', 'portal-activities'],
      ['/admission', 'portal-admission'],
      ['/explore/daily', 'public-explore-daily'],
      ['/explore/play', 'public-explore-play'],
      ['/news', 'public-news'],
      ['/news/kegiatan-siswa', 'public-news-detail'],
      ['/articles', 'public-articles'],
      ['/articles/fiqih-ibadah', 'public-article-detail'],
      ['/announcements', 'public-announcements'],
      ['/announcements/libur-ramadhan', 'public-announcement-detail'],
      ['/agenda', 'public-agenda'],
      ['/agenda/rapat-orang-tua', 'public-agenda-detail'],
      ['/gallery', 'public-gallery'],
      ['/explore', 'public-explore'],
      ['/brochure', 'public-brochure'],
      ['/gallery/wisuda-2026', 'public-gallery-detail'],
      ['/tentang-kami', 'public-page'],
    ]

    for (const [path, expectedName] of publicCases) {
      const resolved = instance.resolve(path)
      expect(resolved.name).toBe(expectedName)
      expect(resolved.matched[0]?.components?.default).toBe(publicLayout)
      expect(resolved.meta.requiresAuth).toBeFalsy()
    }

    const adminCases: readonly [string, string, string][] = [
      ['/admin/news', 'admin-news', 'portal-posts.read'],
      ['/admin/articles', 'admin-articles', 'portal-posts.read'],
      ['/admin/announcements', 'admin-announcements', 'portal-posts.read'],
      ['/admin/content/new/berita', 'admin-post-new', 'portal-posts.create'],
      ['/admin/content/post-1', 'admin-post-edit', 'portal-posts.update'],
      ['/admin/categories', 'admin-categories', 'portal-categories.read'],
      ['/admin/tags', 'admin-tags', 'portal-tags.read'],
      ['/admin/pages', 'admin-pages', 'portal-pages.read'],
      ['/admin/pages/new', 'admin-page-new', 'portal-pages.create'],
      ['/admin/pages/page-1', 'admin-page-edit', 'portal-pages.update'],
      ['/admin/menu', 'admin-menu', 'portal-pages.read'],
      ['/admin/home', 'admin-homepage-settings', 'portal-settings.read'],
      ['/admin/profile', 'admin-school-profile', 'portal-settings.read'],
      ['/admin/agenda', 'admin-agenda', 'portal-agendas.read'],
      ['/admin/agenda/new', 'admin-agenda-new', 'portal-agendas.create'],
      ['/admin/agenda/ag-1', 'admin-agenda-edit', 'portal-agendas.update'],
      ['/admin/gallery', 'admin-gallery', 'portal-albums.read'],
      ['/admin/gallery/new', 'admin-album-new', 'portal-albums.create'],
      ['/admin/gallery/alb-1', 'admin-album-edit', 'portal-albums.update'],
      ['/admin/stories', 'admin-stories', 'portal-stories.read'],
      ['/admin/stories/new', 'admin-story-new', 'portal-stories.create'],
      ['/admin/stories/x-1', 'admin-story-edit', 'portal-stories.update'],
      ['/admin/works', 'admin-works', 'portal-works.read'],
      ['/admin/works/new', 'admin-work-new', 'portal-works.create'],
      ['/admin/works/x-1', 'admin-work-edit', 'portal-works.update'],
      [
        '/admin/employee-messages',
        'admin-employee-messages',
        'portal-employee-messages.read',
      ],
      [
        '/admin/employee-messages/new',
        'admin-employee-message-new',
        'portal-employee-messages.create',
      ],
      [
        '/admin/employee-messages/x-1',
        'admin-employee-message-edit',
        'portal-employee-messages.update',
      ],
    ]

    for (const [path, expectedName, expectedPermission] of adminCases) {
      const resolved = instance.resolve(path)
      expect(resolved.name).toBe(expectedName)
      expect(resolved.matched[0]?.components?.default).toBe(appLayout)
      expect(resolved.meta.requiresAuth).toBe(true)
      expect(resolved.meta.requiredPermission).toBe(expectedPermission)
    }

    const preview = instance.resolve('/admin/profile/preview')
    expect(preview.name).toBe('admin-school-profile-preview')
    expect(preview.meta.requiresAuth).toBe(true)
    expect(preview.meta.requiredPermission).toBe('portal-settings.read')

    for (const staticPath of ['/login', '/profile', '/dashboard']) {
      expect(instance.resolve(staticPath).name).not.toBe('public-page')
    }
  })

  it.each([
    ['/#ekskul', '/activities#ekskul'],
    ['/#aman', '/services#aman'],
    ['/#struktur', '/about#struktur'],
    ['/#tanya-jawab', '/admission#tanya-jawab'],
    ['/#seragam', '/students#seragam'],
    ['/students#karya', '/activities#karya'],
    ['/explore#learn', '/explore/learn'],
    ['/explore#memorization', '/explore/daily#memorization'],
    ['/explore#prayer-title', '/prayer-times'],
    ['/explore/daily#prayer-title', '/prayer-times'],
    ['/explore#facts', '/explore/play#facts'],
    ['/explore#passport', '/explore#passport'],
    ['/students#unknown', '/students#unknown'],
    ['/news#kabar', '/news#kabar'],
  ])('leads the old address %s to %s', async (from, to) => {
    const instance = createTestRouter()
    instance.beforeEach(redirectOldAddress)
    await instance.push(from)
    expect(instance.currentRoute.value.fullPath).toBe(to)
  })

  it('stays in place when only the month of the prayer times changes', async () => {
    const instance = createTestRouter()
    const at = (address: string) =>
      instance.resolve(address) as RouteLocationNormalized
    const jump = (to: string, from: string) =>
      portalScrollBehavior(at(to), at(from), null)
    expect(await jump('/prayer-times?month=2027-02', '/prayer-times')).toBe(
      false,
    )
    expect(await jump('/prayer-times', '/')).toEqual({ top: 0 })
    expect(await jump('/news?page=2', '/news')).toEqual({ top: 0 })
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
    expect(portalRouteGuard(router.resolve('/profile'))).toMatchObject({
      name: 'login',
    })
    expect(
      portalRouteGuard({
        path: '/admin/news',
        meta: { requiresAuth: true, requiredPermission: 'portal-posts.read' },
      }),
    ).toMatchObject({ name: 'login' })
  })

  it('brings staff back to their dashboard after the login', async () => {
    const instance = createRouter({ history: createMemoryHistory(), routes })
    instance.beforeEach(portalRouteGuard)
    await instance.push('/dashboard')
    expect(instance.currentRoute.value.fullPath).toBe(
      '/login?redirect=/dashboard',
    )
  })

  it('hydrates user from authSessionService when store is empty', () => {
    vi.spyOn(authSessionService, 'hydrateUser').mockReturnValue({
      id: 'editor-1',
      username: 'editor1',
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
      username: 'agenda1',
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
    document.getElementById('kurikulum')?.remove()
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
    const section = document.createElement('section')
    section.id = 'kurikulum'
    section.style.scrollMarginTop = '160px'
    document.body.append(section)

    const fakeRoute = { hash: '#kurikulum' } as RouteLocationNormalized
    expect(await portalScrollBehavior(fakeRoute, fakeRoute, null)).toEqual({
      el: '#kurikulum',
      behavior: 'smooth',
      top: 160,
    })

    vi.stubGlobal('window', {
      matchMedia: vi.fn().mockReturnValue({ matches: true }),
    })
    expect(await portalScrollBehavior(fakeRoute, fakeRoute, null)).toEqual({
      el: '#kurikulum',
      behavior: 'auto',
      top: 160,
    })

    const plainRoute = { hash: '', meta: {} } as RouteLocationNormalized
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
    const section = document.createElement('section')
    vi.spyOn(document, 'querySelector').mockImplementation(() =>
      ready ? section : null,
    )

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
      const route = { hash, meta: {} } as RouteLocationNormalized
      await expect(portalScrollBehavior(route, route, null)).resolves.toEqual({
        top: 0,
      })
    }
  })
})
