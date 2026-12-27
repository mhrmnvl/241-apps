// @vitest-environment happy-dom
import { beforeEach, describe, expect, it } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { examRouteGuard } from './index'
import { landingPath, routes } from './routes'

const appLayout = routes.find(
  (route) => route.path === '/' && route.children,
)?.component

const makeRouter = () =>
  createRouter({ history: createMemoryHistory(), routes })

describe('exam route tree', () => {
  it.each(['/profile', '/profile/edit', '/login', '/oauth/callback'])(
    'resolves %s',
    (path) => {
      expect(makeRouter().resolve(path).name).not.toBe('not-found')
    },
  )

  it.each([
    '/assessment/items',
    '/student-scores',
    '/report-card',
    '/attendance/input',
    '/exam-scores',
    '/dashboard',
  ])('does not resolve %s', (path) => {
    expect(makeRouter().resolve(path).name).toBe('not-found')
  })

  it('keeps route names unique across the router', () => {
    const names = makeRouter()
      .getRoutes()
      .map((r) => r.name)
      .filter((name): name is string | symbol => Boolean(name))
    expect(new Set(names).size).toBe(names.length)
  })

  it('renders every layout child route inside the shipped app layout with breadcrumbs', () => {
    const instance = makeRouter()
    const layout = routes.find((route) => route.path === '/')
    for (const child of layout?.children ?? []) {
      const resolved = instance.resolve(child.path)
      expect(resolved.matched, child.path).toHaveLength(2)
      expect(resolved.matched[0]?.components?.default, child.path).toBe(
        appLayout,
      )
      expect(child.meta?.breadcrumbs, `${String(child.name)}`).toBeDefined()
    }
  })
})

describe('landing route', () => {
  it('follows the strongest exam permission the user holds', () => {
    expect(landingPath(['exam-rooms.supervise'])).toBe('/exam/rooms')
    expect(landingPath(['exam-rooms.technician'])).toBe('/exam/rooms')
    expect(landingPath(['exam-schedules.read', 'exam-events.read'])).toBe(
      '/exam/schedules',
    )
    expect(
      landingPath(['exam-schedules.read', 'exam-schedules.manage-all']),
    ).toBe('/exam/schedules')
    expect(landingPath(['exam-schedules.read'])).toBe('/classwork/schedules')
    expect(landingPath(['exam-events.read'])).toBe('/exam/events')
    expect(landingPath(['exam-packages.read'])).toBe('/exam/packages')
    expect(landingPath(['exam-grading.read'])).toBe('/exam/grading')
    expect(landingPath(['exam-grading.read-all'])).toBe('/exam/grading')
    expect(landingPath(['exam-rooms.read-all'])).toBe('/exam/rooms')
    expect(landingPath(['exam-sessions.take'])).toBe('/my-exams')
  })

  it('falls back to the profile page, which needs no permission', () => {
    const fallback = landingPath(['exam-rooms.read'])
    expect(fallback).toBe('/profile')

    const resolved = makeRouter().resolve(fallback)
    expect(resolved.name).not.toBe('not-found')
    expect(resolved.meta.requiresAuth).toBe(true)
    expect(resolved.meta.requiredPermission).toBeUndefined()
  })
})

describe('examRouteGuard', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    localStorage.clear()
  })

  it('redirects unauthenticated users away from protected routes to login', () => {
    expect(
      examRouteGuard({ path: '/profile', meta: { requiresAuth: true } }),
    ).toMatchObject({ name: 'login' })
  })

  it('redirects root path and guest-only routes to landingPath for authenticated users', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'u1',
      username: '12345',
      isActive: true,
      roles: [],
      permissions: ['exam-packages.read'],
    })

    expect(examRouteGuard({ path: '/', meta: {} })).toEqual({
      path: '/exam/packages',
    })
    expect(
      examRouteGuard({ path: '/login', meta: { guestOnly: true } }),
    ).toEqual({ path: '/exam/packages' })
  })

  it('allows access when requiredPermission or requiredAnyPermission matches', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'u1',
      username: '12345',
      isActive: true,
      roles: [],
      permissions: ['exam-events.read'],
    })

    expect(
      examRouteGuard({
        path: '/exam/events',
        meta: { requiredPermission: 'exam-events.read' },
      }),
    ).toBe(true)
    expect(
      examRouteGuard({
        path: '/exam/events',
        meta: {
          requiredAnyPermission: ['exam-events.manage', 'exam-events.read'],
        },
      }),
    ).toBe(true)
  })

  it('redirects to landingPath when lacking permission and breaks redirect loops via /profile', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'u1',
      username: '12345',
      isActive: true,
      roles: [],
      permissions: ['exam-packages.read'],
    })

    expect(
      examRouteGuard({
        path: '/settings/seb',
        meta: { requiredPermission: 'exam-settings.manage' },
      }),
    ).toEqual({ path: '/exam/packages' })

    expect(
      examRouteGuard({
        path: '/exam/packages',
        meta: { requiredPermission: 'exam-settings.manage' },
      }),
    ).toEqual({ path: '/profile' })
  })
})
