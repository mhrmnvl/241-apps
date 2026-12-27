// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import {
  authSessionService,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import { menuSections } from '@/config/menuConfig'
import router, { financeRouteGuard, landingPath } from './router'

const appLayout = router.resolve('/').matched[0]?.components?.default

const EXPECTED_DOMAIN_ROUTE_NAMES = [
  'finance-dashboard',
  'finance-bills',
  'finance-bill-detail',
  'finance-budgets',
  'finance-budget-detail',
  'finance-deposits',
  'finance-fee-configs',
  'finance-integrations',
  'finance-journals',
  'finance-payments',
  'finance-payments-new',
  'finance-report-cashbook',
  'finance-report-fund-cashbook',
  'finance-report-accounting',
  'finance-report-arrears',
  'finance-report-savings',
  'finance-savings',
  'finance-savings-detail',
  'finance-settings-funds',
  'finance-settings-accounts',
  'finance-settings-periods',
  'finance-transactions',
  'finance-transaction-create',
  'finance-transaction-edit',
  'finance-approvals',
  'finance-transfers',
  'finance-my-finance',
] as const

describe('finance router landingPath, 27 domain routes, and guards', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
    vi.spyOn(authSessionService, 'hydrateUser').mockReturnValue(null)
  })

  it('computes landingPath based on held permissions with student fallback to /my-finance', () => {
    expect(landingPath(['finance-dashboards.read'])).toBe('/')
    expect(landingPath(['finance-transactions.approve'])).toBe('/approvals')
    expect(landingPath(['finance-transactions.create'])).toBe('/transactions')
    expect(landingPath(['finance-bills.create'])).toBe('/bills')
    expect(landingPath(['finance-payments.create'])).toBe('/payments')
    expect(landingPath(['finance-savings.transact'])).toBe('/savings')
    expect(landingPath(['finance-reports.read'])).toBe('/reports/cashbook')
    expect(landingPath(['finance-journals.manage'])).toBe('/journals')
    expect(landingPath(['finance-funds.manage'])).toBe('/settings/funds')
    expect(landingPath(['finance-accounts.manage'])).toBe('/settings/accounts')
    expect(landingPath(['finance-fee-configs.manage'])).toBe('/fee-configs')
    expect(landingPath(['finance-periods.close'])).toBe('/settings/periods')
    expect(landingPath(['finance-budgets.read'])).toBe('/budgets')
    expect(landingPath(['finance-integrations.post'])).toBe('/integrations')
    expect(landingPath(['finance-fund-transfers.manage'])).toBe('/transfers')
    expect(landingPath(['finance-bills.read-own'])).toBe('/my-finance')
    expect(landingPath(['finance-savings.read-own'])).toBe('/my-finance')
    expect(landingPath([])).toBe('/profile')
  })

  it('registers all 27 domain routes inside appLayout and resolves every menuSections URL', () => {
    expect(EXPECTED_DOMAIN_ROUTE_NAMES).toHaveLength(27)
    for (const routeName of EXPECTED_DOMAIN_ROUTE_NAMES) {
      expect(router.hasRoute(routeName), `missing route: ${routeName}`).toBe(
        true,
      )
    }

    const urls: string[] = []
    for (const section of menuSections) {
      for (const item of section.items) {
        if (item.url && item.url !== '#') {
          urls.push(item.url)
        }
        for (const child of item.items ?? []) {
          if (child.url && child.url !== '#') {
            urls.push(child.url)
          }
        }
      }
    }

    expect(urls.length).toBeGreaterThanOrEqual(20)
    for (const url of urls) {
      const resolved = router.resolve(url)
      expect(resolved.name, `unresolved menu url: ${url}`).not.toBe('not-found')
      expect(resolved.matched[0]?.components?.default).toBe(appLayout)
    }
  })

  it('resolves profile inside appLayout and redirects unauthenticated navigation to login', () => {
    const resolvedProfile = router.resolve('/profile')
    expect(resolvedProfile.name).toBe('profile-view')
    expect(resolvedProfile.matched[0]?.components?.default).toBe(appLayout)
    expect(financeRouteGuard(resolvedProfile)).toMatchObject({ name: 'login' })
  })

  it('allows authenticated users to access permitted routes and redirects unauthorized ones', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'u1',
      name: 'TU Keuangan',
      username: 'tu',
      isActive: true,
      roles: ['FINANCE_STAFF'],
      permissions: ['finance-dashboards.read'],
    })

    expect(
      financeRouteGuard({
        path: '/approvals',
        meta: {
          requiresAuth: true,
          requiredPermission: 'finance-transactions.approve',
        },
      }),
    ).toEqual({ path: '/' })

    expect(
      financeRouteGuard({
        path: '/profile',
        meta: { requiresAuth: true },
      }),
    ).toBe(true)

    expect(
      financeRouteGuard({
        path: '/login',
        meta: { guestOnly: true },
      }),
    ).toEqual({ path: '/' })
  })
})
