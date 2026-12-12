// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import AddPaymentDialog from './AddPaymentDialog.vue'

const mocks = vi.hoisted(() => ({
  getEligibleApplications: vi.fn(),
  addStaffPayment: vi.fn(),
  getFormOptions: vi.fn(),
}))

vi.mock('../api/paymentQueueApi', () => ({
  getEligibleApplications: mocks.getEligibleApplications,
  addStaffPayment: mocks.addStaffPayment,
}))

vi.mock('../../shared/api/referenceApi', () => ({
  getFormOptions: mocks.getFormOptions,
}))

describe('AddPaymentDialog', () => {
  beforeEach(() => {
    Object.values(mocks).forEach((fn) => fn.mockReset())
    mocks.getEligibleApplications.mockResolvedValue([
      {
        applicationId: 'app-1',
        applicantName: 'Budi Santoso',
        registrationNumber: 'PPDB-2026-0001',
        applicationStatus: 'SUBMITTED',
        waveName: 'Gelombang 1',
        amount: 150000,
      },
    ])
    mocks.getFormOptions.mockResolvedValue({
      bankAccounts: [
        {
          id: 'ba-1',
          bankName: 'BSI',
          accountNumber: '7001234567',
          accountHolder: 'MTs 241',
        },
      ],
    })
  })

  it('loads eligible applications and bank accounts when opened', async () => {
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const wrapper = mount(AddPaymentDialog, {
      props: { open: true, initialApplicationId: 'app-1' },
      global: { plugins: [[VueQueryPlugin, { queryClient }]] },
      attachTo: document.body,
    })
    await flushPromises()

    expect(document.body.textContent).toContain('Catat Pembayaran')
    expect(document.body.textContent).toContain('Budi Santoso')
    wrapper.unmount()
  }, 15_000)
})
