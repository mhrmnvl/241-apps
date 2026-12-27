// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { computed, ref } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { expect, it, vi } from 'vitest'
import { EMPTY_INVENTORY_METADATA } from '../../reference-data/types'
import { circulationService } from '../services/circulationService'
import type { InventoryLoan } from '../types'
import LoanListView from './LoanListView.vue'

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (permission: string) => permission === 'inventory-loans.create',
  }),
  useAuthSession: () => ({ user: ref({ id: 'user-1' }) }),
}))
vi.mock('../../reference-data/composables/useInventoryMetadata', () => ({
  useInventoryMetadata: () => ({
    metadata: computed(() => EMPTY_INVENTORY_METADATA),
  }),
}))
vi.mock('../services/circulationService', () => ({
  circulationService: { listLoans: vi.fn(), cancelLoan: vi.fn() },
}))

function loan(
  loanNumber: string,
  requesterId: string,
  systemKey: 'LOAN_PENDING' | 'LOAN_APPROVED',
): InventoryLoan {
  const statusId = `status-${systemKey}`
  return {
    id: `id-${loanNumber}`,
    loanNumber,
    requesterId,
    expectedReturnDate: '2099-12-20',
    actualReturnDate: null,
    purpose: `Rapat ${loanNumber}`,
    statusId,
    workflowInstanceId: null,
    createdAt: '2026-12-20T00:00:00Z',
    updatedAt: '2026-12-20T00:00:00Z',
    items: [],
    status: {
      id: statusId,
      code: systemKey,
      name: systemKey,
      allowTransactions: false,
      systemKey,
      createdAt: '2026-01-01T00:00:00Z',
    },
  }
}

it('lets the borrower cancel only a loan of their own that still waits', async () => {
  const mine = loan('LN-1', 'user-1', 'LOAN_PENDING')
  vi.mocked(circulationService.listLoans).mockResolvedValue({
    data: [
      mine,
      loan('LN-2', 'user-2', 'LOAN_PENDING'),
      loan('LN-3', 'user-1', 'LOAN_APPROVED'),
    ],
    meta: { total: 3, page: 1, limit: 20 },
  })
  vi.mocked(circulationService.cancelLoan).mockResolvedValue(mine)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/', component: { template: '<div />' } }],
  })
  await router.push('/')
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(LoanListView, {
    attachTo: document.body,
    global: { plugins: [router, [VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()

  const rows = wrapper.findAll('tbody tr')
  const cancelButtons = rows.map((row) =>
    row.findAll('button').filter((button) => button.text() === 'Batalkan'),
  )
  expect(cancelButtons.map((found) => found.length)).toEqual([1, 0, 0])

  await cancelButtons[0]?.[0]?.trigger('click')
  await flushPromises()
  expect(document.body.textContent).toContain('LN-1')
  expect(circulationService.cancelLoan).not.toHaveBeenCalled()
  const confirm = [...document.body.querySelectorAll('button')].find(
    (button) => button.textContent.trim() === 'Batalkan Peminjaman',
  )
  confirm?.click()
  await flushPromises()

  expect(circulationService.cancelLoan).toHaveBeenCalledWith('id-LN-1')
  expect(circulationService.listLoans).toHaveBeenCalledTimes(2)
  wrapper.unmount()
})
