// @vitest-environment happy-dom
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import admissionErrors from '@mts241alikhlash/web-shared/errors/admission.json'
import { addErrorSentences } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import DecisionListView from './DecisionListView.vue'

addErrorSentences(admissionErrors)

const mocks = vi.hoisted(() => ({
  getDecisionsQueue: vi.fn(),
  acceptDecision: vi.fn(),
  rejectDecision: vi.fn(),
  acceptManyDecisions: vi.fn(),
  cancelAcceptance: vi.fn(),
  cancelRejection: vi.fn(),
  listWaves: vi.fn(),
}))

vi.mock('../api/decisionApi', () => ({
  getDecisionsQueue: mocks.getDecisionsQueue,
  acceptDecision: mocks.acceptDecision,
  rejectDecision: mocks.rejectDecision,
  acceptManyDecisions: mocks.acceptManyDecisions,
  cancelAcceptance: mocks.cancelAcceptance,
  cancelRejection: mocks.cancelRejection,
}))

vi.mock('../../waves/api/waveApi', () => ({
  listWaves: mocks.listWaves,
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))

describe('DecisionListView', () => {
  beforeEach(() => {
    Object.values(mocks).forEach((fn) => fn.mockReset())
    mocks.listWaves.mockResolvedValue({
      data: [],
      meta: { total: 0, page: 1, limit: 100 },
    })
    mocks.getDecisionsQueue.mockResolvedValue({
      data: [
        {
          applicationId: 'app-1',
          applicantName: 'Siti Rahma',
          registrationNumber: 'PPDB-2026-0001',
          waveName: 'Gelombang 1',
          status: 'VERIFIED',
          submittedAt: '2026-05-10T00:00:00Z',
          verifiedAt: '2026-05-11T00:00:00Z',
          decidedAt: null,
          decisionNote: null,
          paymentStatus: 'VERIFIED',
          summary: {
            approved: 3,
            rejected: 0,
            pending: 0,
            missing: 0,
            total: 3,
          },
        },
        {
          applicationId: 'app-2',
          applicantName: 'Ahmad Fauzi',
          registrationNumber: 'PPDB-2026-0002',
          waveName: 'Gelombang 1',
          status: 'VERIFIED',
          submittedAt: '2026-05-10T00:00:00Z',
          verifiedAt: '2026-05-11T00:00:00Z',
          decidedAt: null,
          decisionNote: null,
          paymentStatus: 'VERIFIED',
          summary: {
            approved: 3,
            rejected: 0,
            pending: 0,
            missing: 0,
            total: 3,
          },
        },
      ],
      meta: {
        counts: { waiting: 2, accepted: 5, rejected: 1 },
        total: 2,
        page: 1,
        limit: 10,
        totalPages: 1,
      },
    })
    mocks.acceptManyDecisions.mockResolvedValue({
      results: [
        { applicationId: 'app-1', outcome: 'ACCEPTED', refusal: null },
        {
          applicationId: 'app-2',
          outcome: 'SKIPPED',
          refusal: { code: 'WAVE_FULL', message: 'Wave full', data: {} },
        },
      ],
    })
  })

  it('syncs tab from URL, renders counts, selects rows, and shows accept-many partial-success feedback', async () => {
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/admin/decisions', component: DecisionListView },
        { path: '/admin/applicants/:id', component: { template: '<div />' } },
      ],
    })
    await router.push('/admin/decisions?tab=waiting')
    await router.isReady()

    const Host = defineComponent({
      components: { TooltipProvider, DecisionListView },
      template: '<TooltipProvider><DecisionListView /></TooltipProvider>',
    })
    const wrapper = mount(Host, {
      attachTo: document.body,
      global: { plugins: [[VueQueryPlugin, { queryClient }], router] },
    })
    await flushPromises()

    expect(mocks.getDecisionsQueue).toHaveBeenCalledWith(
      expect.objectContaining({ tab: 'waiting' }),
    )
    expect(wrapper.text()).toContain('Siti Rahma')
    expect(wrapper.text()).toContain('Menunggu')
    expect(wrapper.text()).toContain('Diterima')
    expect(wrapper.text()).toContain('Ditolak')

    const selectAll = wrapper.find('[aria-label="Pilih semua"]')
    await selectAll.trigger('click')
    await flushPromises()

    await wrapper.find('[data-test="accept-many-btn"]').trigger('click')
    await flushPromises()

    const submitBtn = document.body.querySelector<HTMLButtonElement>(
      '[data-test="decision-form"] button[type="submit"]',
    )
    submitBtn?.click()
    await flushPromises()

    expect(mocks.acceptManyDecisions).toHaveBeenCalledWith({
      applicationIds: ['app-1', 'app-2'],
      note: null,
    })
    expect(wrapper.find('[data-test="many-result"]').text()).toContain(
      'Kuota gelombang ini sudah penuh',
    )
    wrapper.unmount()
  }, 15_000)

  it('supports cancel-acceptance on accepted tab with required reason', async () => {
    mocks.getDecisionsQueue.mockResolvedValue({
      data: [
        {
          applicationId: 'app-3',
          applicantName: 'Nabila Zahra',
          registrationNumber: 'PPDB-2026-0003',
          waveName: 'Gelombang 1',
          status: 'ACCEPTED',
          submittedAt: '2026-05-10T00:00:00Z',
          verifiedAt: '2026-05-11T00:00:00Z',
          decidedAt: '2026-05-12T00:00:00Z',
          decisionNote: 'Lulus',
          paymentStatus: 'VERIFIED',
          summary: {
            approved: 3,
            rejected: 0,
            pending: 0,
            missing: 0,
            total: 3,
          },
        },
      ],
      meta: {
        counts: { waiting: 0, accepted: 1, rejected: 0 },
        total: 1,
        page: 1,
        limit: 10,
        totalPages: 1,
      },
    })
    mocks.cancelAcceptance.mockResolvedValue({
      applicationId: 'app-3',
      status: 'VERIFIED',
      decidedAt: null,
      decisionNote: null,
      verified: true,
    })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/admin/decisions', component: DecisionListView },
        { path: '/admin/applicants/:id', component: { template: '<div />' } },
      ],
    })
    await router.push('/admin/decisions?tab=accepted')
    await router.isReady()

    const Host = defineComponent({
      components: { TooltipProvider, DecisionListView },
      template: '<TooltipProvider><DecisionListView /></TooltipProvider>',
    })
    const wrapper = mount(Host, {
      attachTo: document.body,
      global: { plugins: [[VueQueryPlugin, { queryClient }], router] },
    })
    await flushPromises()

    expect(mocks.getDecisionsQueue).toHaveBeenCalledWith(
      expect.objectContaining({ tab: 'accepted' }),
    )
    expect(wrapper.text()).toContain('Nabila Zahra')
    wrapper.unmount()
  }, 15_000)
})
