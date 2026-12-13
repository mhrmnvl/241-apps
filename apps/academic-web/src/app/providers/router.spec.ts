// @vitest-environment happy-dom
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import {
  authSessionService,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import router, { academicRouteGuard, landingPath } from './router'

describe('academic router landingPath and guards', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
    vi.spyOn(authSessionService, 'hydrateUser').mockReturnValue(null)
  })

  it('registers root redirect, profile routes, auth routes, and not-found route', () => {
    const rootResolved = router.resolve('/')
    expect(
      rootResolved.matched.some(
        (record) => record.redirect === '/academic/info',
      ),
    ).toBe(true)
    expect(router.resolve('/profile').name).toBe('profile-view')
    expect(router.resolve('/profile/edit').name).toBe('profile-edit')
    expect(router.resolve('/profile/STUDENT/user-1').name).toBe(
      'profile-other-view',
    )
    expect(router.resolve({ name: 'login' }).name).toBe('login')
    expect(router.resolve('/definitely-unknown-route').name).toBe('not-found')
  })

  it('computes landingPath across all permission profiles without infinite redirects', () => {
    expect(landingPath(['academic-calendars.read'])).toBe('/academic/info')
    expect(landingPath(['students.read'])).toBe('/student')
    expect(landingPath(['classrooms.read'])).toBe('/academic/classroom')
    expect(landingPath(['extracurriculars.read'])).toBe(
      '/student/extracurricular',
    )
    expect(landingPath(['achievements.read'])).toBe('/student/achievement')
    expect(landingPath(['schedules.read-own'])).toBe('/academic/my/schedule')
    expect(landingPath(['classrooms.read-own'])).toBe('/academic/my/classroom')
    expect(landingPath([])).toBe('/profile')
    expect(landingPath(['unrelated.read'])).toBe('/profile')

    expect(landingPath(['students.read', 'academic-calendars.read'])).toBe(
      '/academic/info',
    )
    expect(landingPath(['extracurriculars.read', 'students.read'])).toBe(
      '/student',
    )
  })

  it('redirects unauthenticated protected navigation to login', () => {
    expect(academicRouteGuard(router.resolve('/profile'))).toEqual({
      name: 'login',
    })
  })

  it('hydrates user from authSessionService when store is empty', () => {
    vi.spyOn(authSessionService, 'hydrateUser').mockReturnValue({
      id: 'user-1',
      identifier: 'staff1',
      isActive: true,
      name: 'Staf Akademik',
      roles: [],
      permissions: ['academic-calendars.read'],
    })

    expect(
      academicRouteGuard({
        path: '/academic/info',
        meta: {
          requiresAuth: true,
          requiredPermission: 'academic-calendars.read',
        },
      }),
    ).toBe(true)
  })

  it('redirects authenticated guestOnly navigation to landingPath', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'user-1',
      identifier: 'student-staff',
      isActive: true,
      name: 'Staf Kesiswaan',
      roles: [],
      permissions: ['students.read'],
    })
    expect(academicRouteGuard(router.resolve({ name: 'login' }))).toEqual({
      path: '/student',
    })

    store.setUser({
      id: 'user-2',
      identifier: 'ekskul-coord',
      isActive: true,
      name: 'Koordinator Ekskul',
      roles: [],
      permissions: ['extracurriculars.read'],
    })
    expect(academicRouteGuard(router.resolve({ name: 'login' }))).toEqual({
      path: '/student/extracurricular',
    })

    store.setUser({
      id: 'user-3',
      identifier: 'empty-user',
      isActive: true,
      name: 'Pengguna Baru',
      roles: [],
      permissions: [],
    })
    expect(academicRouteGuard(router.resolve({ name: 'login' }))).toEqual({
      path: '/profile',
    })
  })

  it('enforces requiredPermission and requiredAnyPermission without redirect loops', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'user-4',
      identifier: 'student-only',
      isActive: true,
      name: 'Staf Kesiswaan',
      roles: [],
      permissions: ['students.read'],
    })

    expect(
      academicRouteGuard({
        path: '/academic/info',
        meta: {
          requiresAuth: true,
          requiredPermission: 'academic-calendars.read',
        },
      }),
    ).toEqual({ path: '/student' })

    expect(
      academicRouteGuard({
        path: '/student',
        meta: {
          requiresAuth: true,
          requiredPermission: 'academic-years.update',
        },
      }),
    ).toEqual({ path: '/profile' })

    expect(
      academicRouteGuard({
        path: '/learning/teaching-assignment',
        meta: {
          requiresAuth: true,
          requiredAnyPermission: [
            'teaching-assignments.read',
            'teaching-assignments.read-own',
          ],
        },
      }),
    ).toEqual({ path: '/student' })

    store.setUser({
      id: 'user-5',
      identifier: 'teacher',
      isActive: true,
      name: 'Guru Mapel',
      roles: [],
      permissions: ['teaching-assignments.read-own'],
    })
    expect(
      academicRouteGuard({
        path: '/learning/teaching-assignment',
        meta: {
          requiresAuth: true,
          requiredAnyPermission: [
            'teaching-assignments.read',
            'teaching-assignments.read-own',
          ],
        },
      }),
    ).toBe(true)

    store.setUser({
      id: 'user-6',
      identifier: 'zero-perms',
      isActive: true,
      name: 'Tanpa Izin',
      roles: [],
      permissions: [],
    })
    expect(
      academicRouteGuard({
        path: '/academic/info',
        meta: {
          requiresAuth: true,
          requiredPermission: 'academic-calendars.read',
        },
      }),
    ).toEqual({ path: '/profile' })
  })
})
