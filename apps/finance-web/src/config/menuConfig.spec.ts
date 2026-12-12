import { computed, ref } from 'vue'
import { describe, expect, it } from 'vitest'
import { useMenuVisibility } from '@mts241alikhlash/web-shared/composables/useMenuVisibility'
import { menuSections } from './menuConfig'

function visibleUrls(permissions: string[], roles: string[] = []) {
  const { filteredSections } = useMenuVisibility(menuSections, {
    roles: ref(roles),
    permissions: ref(permissions),
  })
  return computed(() =>
    filteredSections.value.flatMap((section) =>
      section.items.flatMap((item) =>
        item.items ? item.items.map((sub) => sub.url) : [item.url],
      ),
    ),
  ).value
}

const FINANCE_STAFF_PERMISSIONS = [
  'finance-dashboards.read',
  'finance-accounts.read',
  'finance-funds.read',
  'finance-periods.read',
  'finance-transactions.read',
  'finance-transactions.create',
  'finance-transactions.submit',
  'finance-fund-transfers.read',
  'finance-journals.read',
  'finance-reports.read',
  'finance-reports.export',
  'finance-fee-configs.read',
  'finance-bills.read',
  'finance-bills.create',
  'finance-payments.read',
  'finance-payments.create',
  'finance-savings.read',
  'finance-savings.transact',
  'finance-integrations.read',
  'finance-budgets.read',
]

const TREASURER_PERMISSIONS = [
  ...FINANCE_STAFF_PERMISSIONS,
  'finance-accounts.manage',
  'finance-funds.manage',
  'finance-periods.close',
  'finance-periods.reopen',
  'finance-transactions.approve',
  'finance-transactions.void',
  'finance-fund-transfers.manage',
  'finance-journals.manage',
  'finance-fee-configs.manage',
  'finance-bills.adjust',
  'finance-bills.void',
  'finance-payments.void',
  'finance-savings.void',
  'finance-integrations.post',
  'finance-budgets.manage',
  'finance-budgets.approve',
]

const PRINCIPAL_PERMISSIONS = [
  'finance-dashboards.read',
  'finance-reports.read',
  'finance-reports.export',
  'finance-budgets.read',
]

describe('menuConfig RBAC visibility', () => {
  it('shows staff operational menus while hiding approvals and manage menus', () => {
    const urls = visibleUrls(FINANCE_STAFF_PERMISSIONS)
    expect(urls).toEqual([
      '/',
      '/transactions',
      '/transfers',
      '/bills',
      '/payments',
      '/deposits',
      '/savings',
      '/reports/cashbook',
      '/reports/fund-cashbook',
      '/reports/accounting',
      '/reports/arrears',
      '/reports/savings',
      '/budgets',
    ])
    expect(urls).not.toContain('/approvals')
    expect(urls).not.toContain('/my-finance')
  })

  it('shows treasurer all staff items excluding /my-finance', () => {
    const urls = visibleUrls(TREASURER_PERMISSIONS)
    expect(urls).toEqual([
      '/',
      '/transactions',
      '/transfers',
      '/approvals',
      '/bills',
      '/payments',
      '/deposits',
      '/savings',
      '/reports/cashbook',
      '/reports/fund-cashbook',
      '/reports/accounting',
      '/reports/arrears',
      '/reports/savings',
      '/journals',
      '/budgets',
      '/integrations',
      '/settings/funds',
      '/settings/accounts',
      '/settings/periods',
      '/fee-configs',
    ])
    expect(urls).not.toContain('/my-finance')
  })

  it('shows principal only dashboard, reports, and budgets', () => {
    expect(visibleUrls(PRINCIPAL_PERMISSIONS)).toEqual([
      '/',
      '/reports/cashbook',
      '/reports/fund-cashbook',
      '/reports/accounting',
      '/reports/arrears',
      '/reports/savings',
      '/budgets',
    ])
  })

  it('shows students only /my-finance', () => {
    expect(visibleUrls(['finance-bills.read-own'])).toEqual(['/my-finance'])
    expect(visibleUrls(['finance-savings.read-own'])).toEqual(['/my-finance'])
  })

  it('keeps every inline Indonesian menu label at most 26 characters', () => {
    const labels = menuSections.flatMap((section) => [
      section.label,
      ...section.items.flatMap((item) => [
        item.title,
        ...(item.items ?? []).map((sub) => sub.title),
      ]),
    ])
    for (const label of labels) {
      expect(label).not.toMatch(/^menu\./)
      expect(label.length, `${label} exceeds 26 chars`).toBeLessThanOrEqual(26)
    }
  })
})
