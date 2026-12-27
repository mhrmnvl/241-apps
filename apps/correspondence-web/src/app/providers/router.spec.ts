// @vitest-environment happy-dom
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import {
  authSessionService,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import { correspondenceMenuSections } from '@/config/menuConfig'
import router, { correspondenceRouteGuard, landingPath, routes } from './router'

const appLayout = routes.find(
  (route) => route.path === '/' && route.children,
)?.component

const createTestRouter = () =>
  createRouter({ history: createMemoryHistory(), routes })

describe('correspondence router landingPath and guards', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
    vi.spyOn(authSessionService, 'hydrateUser').mockReturnValue(null)
  })

  it('resolves every menu item url to a defined route inside appLayout', () => {
    const instance = createTestRouter()
    for (const section of correspondenceMenuSections) {
      for (const item of section.items) {
        for (const target of item.items ?? [item]) {
          const resolved = instance.resolve(target.url)
          expect(resolved.name, target.url).not.toBe('not-found')
          expect(resolved.meta.requiresAuth, target.url).toBe(true)
          expect(resolved.meta.breadcrumbs, target.url).toBeDefined()
          expect(resolved.matched[0]?.components?.default, target.url).toBe(
            appLayout,
          )
        }
      }
    }
  })

  it('enforces exact permission metadata on all 6 correspondence routes', () => {
    const instance = createTestRouter()

    expect(instance.resolve('/').meta.requiredAnyPermission).toEqual([
      'correspondence-letters.read',
      'correspondence-incoming.read',
      'correspondence-dispositions.read',
    ])
    expect(instance.resolve('/outgoing').meta.requiredPermission).toBe(
      'correspondence-letters.read',
    )
    expect(instance.resolve('/incoming').meta.requiredPermission).toBe(
      'correspondence-incoming.read',
    )
    const myDispositions = instance.resolve('/my-dispositions')
    expect(myDispositions.name).toBe('correspondence-my-dispositions')
    expect(myDispositions.meta.requiredPermission).toBe(
      'correspondence-dispositions.read-own',
    )
    expect(instance.resolve('/templates').meta.requiredPermission).toBe(
      'correspondence-categories.read',
    )
    expect(instance.resolve('/settings').meta.requiredPermission).toBe(
      'correspondence-settings.read',
    )
  })

  it('mounts all 10 real correspondence routes as lazy views inside appLayout', () => {
    const instance = createTestRouter()
    const targets = [
      ['/', 'correspondence-dashboard'],
      ['/outgoing', 'correspondence-outgoing-list'],
      ['/outgoing/new', 'correspondence-outgoing-new'],
      ['/outgoing/letter-1', 'correspondence-outgoing-detail'],
      ['/outgoing/letter-1/print', 'correspondence-outgoing-print'],
      ['/incoming', 'correspondence-incoming'],
      ['/incoming/inc-1', 'correspondence-incoming-detail'],
      ['/my-dispositions', 'correspondence-my-dispositions'],
      ['/templates', 'correspondence-templates'],
      ['/settings', 'correspondence-settings'],
    ] as const

    for (const [path, expectedName] of targets) {
      const resolved = instance.resolve(path)
      expect(resolved.name, path).toBe(expectedName)
      expect(resolved.meta.requiresAuth, path).toBe(true)
      expect(resolved.matched[0]?.components?.default, path).toBe(appLayout)
      expect(typeof resolved.matched.at(-1)?.components?.default, path).toBe(
        'function',
      )
    }
  })

  it('computes landingPath priority across correspondence permissions', () => {
    expect(landingPath(['correspondence-letters.read'])).toBe('/')
    expect(landingPath(['correspondence-incoming.read'])).toBe('/')
    expect(landingPath(['correspondence-dispositions.read'])).toBe('/')
    expect(
      landingPath([
        'correspondence-letters.read',
        'correspondence-dispositions.read-own',
      ]),
    ).toBe('/')
    expect(
      landingPath([
        'correspondence-dispositions.read-own',
        'correspondence-dispositions.update-own',
      ]),
    ).toBe('/my-dispositions')
    expect(landingPath(['correspondence-dispositions.read-own'])).toBe(
      '/my-dispositions',
    )
    expect(landingPath(['correspondence-categories.read'])).toBe('/templates')
    expect(landingPath(['correspondence-settings.read'])).toBe('/settings')
    expect(landingPath([])).toBe('/profile')
  })

  it('hydrates user from authSessionService when store is empty', () => {
    vi.spyOn(authSessionService, 'hydrateUser').mockReturnValue({
      id: 'user-hydrated',
      username: 'tu-hydrated',
      isActive: true,
      name: 'Staf TU',
      roles: [],
      permissions: ['correspondence-letters.read'],
    })

    expect(correspondenceRouteGuard(router.resolve('/outgoing'))).toBe(true)
    expect(useAuthStore().user?.id).toBe('user-hydrated')
  })

  it('redirects unauthenticated protected navigation to login', () => {
    expect(correspondenceRouteGuard(router.resolve('/'))).toMatchObject({
      name: 'login',
    })
    expect(correspondenceRouteGuard(router.resolve('/outgoing'))).toMatchObject(
      {
        name: 'login',
      },
    )
    expect(correspondenceRouteGuard(router.resolve('/settings'))).toMatchObject(
      {
        name: 'login',
      },
    )
  })

  it('redirects authenticated guestOnly navigation to landingPath', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'staff-1',
      username: 'pegawai1',
      isActive: true,
      name: 'Pegawai',
      roles: [],
      permissions: ['correspondence-dispositions.read-own'],
    })

    expect(correspondenceRouteGuard(router.resolve({ name: 'login' }))).toEqual(
      {
        path: '/my-dispositions',
      },
    )
  })

  it('redirects missing permissions to landingPath without redirect loops', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'staff-2',
      username: 'pegawai2',
      isActive: true,
      name: 'Pegawai',
      roles: [],
      permissions: [
        'correspondence-dispositions.read-own',
        'correspondence-dispositions.update-own',
      ],
    })

    expect(correspondenceRouteGuard(router.resolve('/'))).toEqual({
      path: '/my-dispositions',
    })
    expect(correspondenceRouteGuard(router.resolve('/outgoing'))).toEqual({
      path: '/my-dispositions',
    })
    expect(correspondenceRouteGuard(router.resolve('/my-dispositions'))).toBe(
      true,
    )

    store.setUser({
      id: 'guest-1',
      username: 'guest1',
      isActive: true,
      name: 'Tamu',
      roles: [],
      permissions: [],
    })

    expect(correspondenceRouteGuard(router.resolve('/'))).toEqual({
      path: '/profile',
    })
    expect(correspondenceRouteGuard(router.resolve('/settings'))).toEqual({
      path: '/profile',
    })

    store.setUser({
      id: 'loop-1',
      username: 'loop1',
      isActive: true,
      name: 'Uji Loop',
      roles: [],
      permissions: ['correspondence-settings.read'],
    })

    expect(
      correspondenceRouteGuard({
        path: '/settings',
        meta: {
          requiresAuth: true,
          requiredPermission: 'correspondence-settings.manage',
        },
      }),
    ).toEqual({
      path: '/profile',
    })
  })

  it('allows users holding any dashboard read permission onto /', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'tu-1',
      username: 'tu1',
      isActive: true,
      name: 'Staf TU',
      roles: [],
      permissions: ['correspondence-letters.read'],
    })

    expect(correspondenceRouteGuard(router.resolve('/'))).toBe(true)

    store.setUser({
      id: 'lead-1',
      username: 'lead1',
      isActive: true,
      name: 'Pimpinan',
      roles: [],
      permissions: [
        'correspondence-incoming.read',
        'correspondence-dispositions.read',
      ],
    })

    expect(correspondenceRouteGuard(router.resolve('/'))).toBe(true)
  })
})
