// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import {
  authSessionService,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import router, { appLayout, financeRouteGuard, landingPath } from './router'

describe('finance router landingPath and guards', () => {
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

  it('resolves profile inside appLayout and redirects unauthenticated navigation to login', () => {
    const resolvedProfile = router.resolve('/profile')
    expect(resolvedProfile.matched[0]?.components?.default).toBe(appLayout)
    expect(financeRouteGuard(resolvedProfile)).toEqual({ name: 'login' })
  })

  it('allows authenticated users to access permitted routes and redirects unauthorized ones', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'u1',
      name: 'TU Keuangan',
      identifier: 'tu',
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
