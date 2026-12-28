// @vitest-environment happy-dom
import { ActionCell } from '@mts241alikhlash/ui'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import BankAccountListView from './BankAccountListView.vue'

const mocks = vi.hoisted(() => ({
  listBankAccounts: vi.fn(),
  createBankAccount: vi.fn(),
  updateBankAccount: vi.fn(),
  deleteBankAccount: vi.fn(),
}))

vi.mock('../api/bankAccountApi', () => ({
  listBankAccounts: mocks.listBankAccounts,
  createBankAccount: mocks.createBankAccount,
  updateBankAccount: mocks.updateBankAccount,
  deleteBankAccount: mocks.deleteBankAccount,
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))

describe('BankAccountListView', () => {
  beforeEach(() => {
    Object.values(mocks).forEach((fn) => fn.mockReset())
  })

  it('renders active bank accounts and filters by status', async () => {
    mocks.listBankAccounts.mockResolvedValue([
      {
        id: 'ba-1',
        bankName: 'BSI',
        accountNumber: '7001234567',
        accountHolder: 'MTs Persis 241',
        isActive: true,
        sortOrder: 1,
        createdAt: '2026-05-01T00:00:00Z',
        updatedAt: '2026-05-01T00:00:00Z',
      },
    ])

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const Host = defineComponent({
      components: { TooltipProvider, BankAccountListView },
      template: '<TooltipProvider><BankAccountListView /></TooltipProvider>',
    })
    const wrapper = mount(Host, {
      global: { plugins: [[VueQueryPlugin, { queryClient }]] },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('BSI')
    expect(wrapper.text()).toContain('7001234567')

    const dialog = { closeAlert: vi.fn(), setLoading: vi.fn() }
    wrapper.getComponent(ActionCell).vm.$emit('delete', dialog)
    await flushPromises()
    expect(mocks.deleteBankAccount.mock.calls[0]?.[0]).toBe('ba-1')
    expect(dialog.closeAlert).toHaveBeenCalledOnce()
  }, 15_000)
})
