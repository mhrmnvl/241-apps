// @vitest-environment happy-dom
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createRouteGuard, installRouteTitle } from './routeGuard'
import { authSessionService } from './services/authSessionService'
import { useAuthStore } from './stores/authStore'

const guard = createRouteGuard({
  home: (permissions) =>
    permissions.includes('items.read') ? '/items' : { path: '/start' },
})

function user(permissions: string[]) {
  return {
    id: 'user-1',
    username: 'guru',
    isActive: true,
    roles: [],
    permissions,
  }
}

const items = {
  path: '/items',
  meta: { requiresAuth: true, requiredPermission: 'items.read' },
}

describe('createRouteGuard', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
    window.localStorage.clear()
  })

  it('sends visitors without a session to login', () => {
    expect(guard(items)).toMatchObject({ name: 'login' })
    expect(
      guard({ path: '/items', meta: { requiredPermission: 'items.read' } }),
    ).toMatchObject({ name: 'login' })
    expect(guard({ path: '/open', meta: {} })).toBe(true)
  })

  it('sends signed-in users away from guest pages to their home', () => {
    const login = { path: '/login', meta: { guestOnly: true } }
    expect(guard(login)).toBe(true)
    useAuthStore().setUser(user(['items.read']))
    expect(guard(login)).toBe('/items')
  })

  it('opens a route for the exact permission or any listed one', () => {
    useAuthStore().setUser(user(['items.read']))
    expect(guard(items)).toBe(true)
    expect(
      guard({
        path: '/any',
        meta: { requiredAnyPermission: ['other', 'items.read'] },
      }),
    ).toBe(true)
  })

  it('sends denied users home, or to the profile when home itself is denied', () => {
    useAuthStore().setUser(user([]))
    expect(guard(items)).toEqual({ path: '/start' })
    expect(
      guard({ path: '/start', meta: { requiredPermission: 'items.read' } }),
    ).toEqual({ path: '/profile' })
  })

  it('recognises a home given by name or as a plain path', () => {
    useAuthStore().setUser(user([]))
    const meta = { requiredPermission: 'items.read' }
    const byName = createRouteGuard({ home: () => ({ name: 'dashboard' }) })
    const byPath = createRouteGuard({ home: () => '/dashboard' })
    const denied = { path: '/dashboard', name: 'dashboard', meta }
    expect(byName(denied)).toEqual({ path: '/profile' })
    expect(byPath(denied)).toEqual({ path: '/profile' })
    expect(byName({ path: '/other', name: 'other', meta })).toEqual({
      name: 'dashboard',
    })
  })

  it('runs the before hook after the stored user is restored', () => {
    vi.spyOn(authSessionService, 'hydrateUser').mockReturnValue(
      user(['items.read']),
    )
    const before = vi.fn((to: { path: string }) =>
      to.path === '/' ? '/landing' : undefined,
    )
    const hooked = createRouteGuard({ home: () => '/start', before })

    expect(hooked({ path: '/', meta: {} })).toBe('/landing')
    expect(before).toHaveBeenCalledWith({ path: '/', meta: {} }, ['items.read'])
    expect(hooked(items)).toBe(true)
  })

  it('skips the remaining checks when the before hook allows the route', () => {
    const open = createRouteGuard({ home: () => '/start', before: () => true })
    expect(open(items)).toBe(true)
  })

  it.each([
    ['the requested address', '/items?page=2', '/items?page=2'],
    ['the address before the app redirected it', '/', '/'],
  ])('keeps %s on the login page', async (_, opened, kept) => {
    const component = { render: () => null }
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/', redirect: '/items' },
        { path: '/login', name: 'login', component },
        { path: '/items', component, meta: { requiresAuth: true } },
      ],
    })
    router.beforeEach(createRouteGuard({ home: () => '/' }))
    await router.push(opened)
    expect(router.currentRoute.value.name).toBe('login')
    expect(router.currentRoute.value.query.redirect).toBe(kept)
  })

  it('decides access and home with the permissions the app derives', () => {
    const home = vi.fn(() => '/admin')
    const derived = createRouteGuard({
      home,
      permissionsFor: (held) => held.filter((code) => code !== 'items.read'),
    })
    useAuthStore().setUser(user(['items.read', 'admin.read']))
    expect(derived(items)).toBe('/admin')
    expect(home).toHaveBeenCalledWith(['admin.read'])
  })
})

describe('installRouteTitle', () => {
  function routerWithTitles() {
    const component = { render: () => null }
    return createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/a', component, meta: { title: 'Siswa' } },
        { path: '/b', component },
      ],
    })
  }

  it('shows the route title and keeps the last one when a route has none', async () => {
    const router = routerWithTitles()
    installRouteTitle(router)
    await router.push('/a')
    expect(document.title).toBe('Siswa')
    await router.push('/b')
    expect(document.title).toBe('Siswa')
  })

  it('formats every title when the app gives a format', async () => {
    const router = routerWithTitles()
    installRouteTitle(router, (title) => (title ? `${title} | PPDB` : 'PPDB'))
    await router.push('/a')
    expect(document.title).toBe('Siswa | PPDB')
    await router.push('/b')
    expect(document.title).toBe('PPDB')
  })
})
