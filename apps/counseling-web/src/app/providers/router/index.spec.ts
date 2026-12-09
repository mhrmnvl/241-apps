// @vitest-environment happy-dom
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import {
  authSessionService,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import { menuSections } from '@/config/menuConfig'
import router, { counselingRouteGuard, landingPath } from './index'

describe('counseling router landingPath and guards', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
    vi.spyOn(authSessionService, 'hydrateUser').mockReturnValue(null)
  })

  it('routes dashboard readers to root and falls back by permission priority', () => {
    expect(landingPath(['counseling-dashboard.read'])).toBe('/')
    expect(landingPath(['counseling-incidents.read'])).toBe('/incidents')
    expect(landingPath(['counseling-cases.read'])).toBe('/cases')
    expect(landingPath(['counseling-gate-passes.read'])).toBe('/gate-passes')
    expect(landingPath(['counseling-letters.read'])).toBe('/letters')
    expect(landingPath(['counseling-activities.read'])).toBe('/activities')
    expect(landingPath(['counseling-ethics.read'])).toBe('/ethics')
    expect(landingPath(['counseling-letters.settings'])).toBe(
      '/letter-settings',
    )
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
    expect(router.resolve('/students/stu-101').name).toBe(
      'counseling-student-detail',
    )
    expect(router.resolve('/students/stu-101').meta.requiredPermission).toBe(
      'counseling-dashboard.read',
    )
    expect(router.resolve('/incidents/inc-1').name).toBe(
      'counseling-incident-detail',
    )
    expect(router.resolve('/incidents/inc-1').meta.requiredPermission).toBe(
      'counseling-incidents.read',
    )
    expect(router.resolve('/cases/case-1').name).toBe('counseling-case-detail')
    expect(router.resolve('/cases/case-1').meta.requiredPermission).toBe(
      'counseling-cases.read',
    )
    expect(router.resolve('/gate-passes').name).toBe('counseling-gate-passes')
    expect(router.resolve('/gate-passes').meta.requiredPermission).toBe(
      'counseling-gate-passes.read',
    )
    expect(router.resolve('/activities/act-1').name).toBe(
      'counseling-activity-detail',
    )
    expect(router.resolve('/activities/act-1').meta.requiredPermission).toBe(
      'counseling-activities.read',
    )
  })

  it('redirects unauthenticated protected navigation to login', () => {
    expect(counselingRouteGuard(router.resolve('/incidents'))).toEqual({
      name: 'login',
    })
  })

  it('redirects authenticated guestOnly navigation to landingPath', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'user-1',
      identifier: 'bk1',
      isActive: true,
      name: 'Guru BK',
      roles: [],
      permissions: ['counseling-dashboard.read', 'counseling-cases.read'],
    })

    expect(counselingRouteGuard(router.resolve({ name: 'login' }))).toEqual({
      path: '/',
    })
  })

  it('redirects missing requiredPermission to landingPath without looping', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'user-2',
      identifier: 'staff1',
      isActive: true,
      name: 'Staf',
      roles: [],
      permissions: ['counseling-incidents.read'],
    })

    expect(counselingRouteGuard(router.resolve('/letter-settings'))).toEqual({
      path: '/incidents',
    })

    store.setUser({
      id: 'user-3',
      identifier: 'guest',
      isActive: true,
      name: 'Tamu',
      roles: [],
      permissions: [],
    })

    expect(counselingRouteGuard(router.resolve('/letter-settings'))).toEqual({
      path: '/profile',
    })
  })
})
