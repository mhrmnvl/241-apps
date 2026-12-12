// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import AddPaymentView from './AddPaymentView.vue'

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

describe('AddPaymentView', () => {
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

  it('renders staff payment entry page with eligible applicant preselected from query', async () => {
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/admin/payments', component: { template: '<div />' } },
        { path: '/admin/payments/new', component: AddPaymentView },
      ],
    })
    await router.push('/admin/payments/new?applicationId=app-1')
    await router.isReady()

    const wrapper = mount(AddPaymentView, {
      global: { plugins: [[VueQueryPlugin, { queryClient }], router] },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('Catat Pembayaran')
    expect(wrapper.text()).toContain('Budi Santoso')
    expect(wrapper.text()).toContain('150.000')
  }, 15_000)
})
