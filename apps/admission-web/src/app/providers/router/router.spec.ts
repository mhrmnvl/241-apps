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

  it('gives staff an entry of their own next to the public login page', async () => {
    const instance = createRouter({ history: createMemoryHistory(), routes })
    instance.beforeEach(admissionRouteGuard)
    await instance.push('/login/staff')
    expect(instance.currentRoute.value.name).toBe('staff-login')

    useAuthStore().setUser({
      id: 'staff-1',
      username: 'panitia',
      isActive: true,
      roles: [],
      permissions: ['admissions.read'],
    })
    expect(admissionRouteGuard(instance.resolve({ name: 'staff-login' }))).toBe(
      '/admin',
    )
  })

  it('redirects unauthenticated protected navigation to login', () => {
    expect(
      admissionRouteGuard({
        path: '/dashboard',
        meta: { requiresAuth: true },
      }),
    ).toMatchObject({ name: 'login' })

    expect(
      admissionRouteGuard({
        path: '/admin/waves',
        meta: {
          requiresAuth: true,
          requiredPermission: 'admission-waves.read',
        },
      }),
    ).toMatchObject({ name: 'login' })
  })

  it('redirects authenticated users away from guestOnly routes to home route', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'staff-1',
      username: 'staff@example.com',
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
      username: 'calon@example.com',
      isActive: true,
      name: 'Calon Siswa',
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
      username: 'panitia@example.com',
      isActive: true,
      name: 'Panitia PPDB',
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
      username: 'empty@example.com',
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
      username: 'panitia3@example.com',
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

  it('registers all 21 admission views plus auth, profile, and fallback routes with exact permissions', () => {
    const instance = createRouter({ history: createMemoryHistory(), routes })
    const expected: {
      path: string
      name: string
      permission?: string
      requiresAuth?: boolean
    }[] = [
      { path: '/', name: 'landing' },
      { path: '/login', name: 'login' },
      {
        path: '/admin/landing/preview',
        name: 'admin-landing-preview',
        permission: 'admission-landing.read',
        requiresAuth: true,
      },
      {
        path: '/registration',
        name: 'applicant-dashboard',
        permission: 'admissions.apply',
        requiresAuth: true,
      },
      {
        path: '/registration/form',
        name: 'applicant-form',
        permission: 'admissions.apply',
        requiresAuth: true,
      },
      {
        path: '/admin',
        name: 'admin-stats',
        permission: 'admissions.read',
        requiresAuth: true,
      },
      {
        path: '/admin/applicants',
        name: 'admin-applications',
        permission: 'admissions.read',
        requiresAuth: true,
      },
      {
        path: '/admin/applicants/app-1',
        name: 'admin-application-detail',
        permission: 'admissions.read',
        requiresAuth: true,
      },
      {
        path: '/admin/applicants/app-1/form',
        name: 'admin-application-form',
        permission: 'admissions.create',
        requiresAuth: true,
      },
      {
        path: '/admin/payments',
        name: 'admin-payments',
        permission: 'admission-payments.read',
        requiresAuth: true,
      },
      {
        path: '/admin/payments/new',
        name: 'admin-payment-new',
        permission: 'admission-payments.create',
        requiresAuth: true,
      },
      {
        path: '/admin/document-reviews',
        name: 'admin-document-reviews',
        permission: 'admission-documents.read',
        requiresAuth: true,
      },
      {
        path: '/admin/document-reviews/app-1',
        name: 'admin-document-review',
        permission: 'admission-documents.read',
        requiresAuth: true,
      },
      {
        path: '/admin/late-documents',
        name: 'admin-late-documents',
        permission: 'admission-late-documents.read',
        requiresAuth: true,
      },
      {
        path: '/admin/decisions',
        name: 'admin-decisions',
        permission: 'admission-decisions.read',
        requiresAuth: true,
      },
      {
        path: '/admin/enrollments',
        name: 'admin-enrollments',
        permission: 'admission-enrollments.read',
        requiresAuth: true,
      },
      {
        path: '/admin/waves',
        name: 'admin-waves',
        permission: 'admission-waves.read',
        requiresAuth: true,
      },
      {
        path: '/admin/bank-accounts',
        name: 'admin-bank-accounts',
        permission: 'admission-bank-accounts.read',
        requiresAuth: true,
      },
      {
        path: '/admin/document-types',
        name: 'admin-document-types',
        permission: 'admission-document-types.read',
        requiresAuth: true,
      },
      {
        path: '/admin/downloads',
        name: 'admin-downloads',
        permission: 'admission-downloads.read',
        requiresAuth: true,
      },
      {
        path: '/admin/announcements',
        name: 'admin-announcements',
        permission: 'admission-announcements.read',
        requiresAuth: true,
      },
      {
        path: '/admin/landing',
        name: 'admin-landing',
        permission: 'admission-landing.read',
        requiresAuth: true,
      },
      { path: '/profile', name: 'profile-view', requiresAuth: true },
      { path: '/unknown-route', name: 'not-found' },
    ]

    for (const item of expected) {
      const resolved = instance.resolve(item.path)
      expect(resolved.name, `route ${item.path}`).toBe(item.name)
      if (item.requiresAuth) {
        expect(resolved.meta.requiresAuth, `auth ${item.path}`).toBe(true)
      }
      if (item.permission) {
        expect(resolved.meta.requiredPermission, `perm ${item.path}`).toBe(
          item.permission,
        )
      }
    }
  })
})
