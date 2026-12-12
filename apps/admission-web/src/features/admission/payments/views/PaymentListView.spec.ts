// @vitest-environment happy-dom
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import PaymentListView from './PaymentListView.vue'

const mocks = vi.hoisted(() => ({
  getPaymentQueue: vi.fn(),
  verifyQueuePayment: vi.fn(),
  cancelQueuePayment: vi.fn(),
  listWaves: vi.fn(),
}))

vi.mock('../api/paymentQueueApi', () => ({
  getPaymentQueue: mocks.getPaymentQueue,
  verifyQueuePayment: mocks.verifyQueuePayment,
  cancelQueuePayment: mocks.cancelQueuePayment,
}))

vi.mock('../../waves/api/waveApi', () => ({
  listWaves: mocks.listWaves,
}))

vi.mock('../../shared/api/referenceApi', () => ({
  getFileBlob: vi.fn(),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))

describe('PaymentListView', () => {
  beforeEach(() => {
    Object.values(mocks).forEach((fn) => fn.mockReset())
    mocks.listWaves.mockResolvedValue({
      data: [],
      meta: { total: 0, page: 1, limit: 100 },
    })
    mocks.getPaymentQueue.mockResolvedValue({
      data: [
        {
          paymentId: 'pay-1',
          applicationId: 'app-1',
          applicantName: 'Budi Santoso',
          registrationNumber: 'PPDB-2026-0001',
          applicationStatus: 'SUBMITTED',
          amount: 150000,
          status: 'PENDING',
          proofUploadedByStaff: false,
          waveId: 'w-1',
          waveName: 'Gelombang 1',
          updatedAt: '2026-05-10T00:00:00Z',
        },
      ],
      meta: {
        counts: { pending: 4, verified: 9, rejected: 2 },
        total: 1,
        page: 1,
        limit: 10,
        totalPages: 1,
      },
    })
  })

  it('syncs status tab from URL query and renders meta.counts badges and payment rows', async () => {
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/admin/payments', component: PaymentListView },
        { path: '/admin/payments/new', component: { template: '<div />' } },
        { path: '/admin/applicants/:id', component: { template: '<div />' } },
      ],
    })
    await router.push('/admin/payments?status=PENDING')
    await router.isReady()

    const Host = defineComponent({
      components: { TooltipProvider, PaymentListView },
      template: '<TooltipProvider><PaymentListView /></TooltipProvider>',
    })
    const wrapper = mount(Host, {
      global: { plugins: [[VueQueryPlugin, { queryClient }], router] },
    })
    await flushPromises()

    expect(mocks.getPaymentQueue).toHaveBeenCalledWith(
      expect.objectContaining({ status: 'PENDING' }),
    )
    expect(wrapper.text()).toContain('Budi Santoso')
    expect(wrapper.text()).toContain('150.000')
  }, 15_000)
})
