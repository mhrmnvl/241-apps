// @vitest-environment happy-dom
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import DocumentReviewListView from './DocumentReviewListView.vue'

const mocks = vi.hoisted(() => ({
  getDocumentReviewQueue: vi.fn(),
  listWaves: vi.fn(),
}))

vi.mock('../api/documentReviewApi', () => ({
  getDocumentReviewQueue: mocks.getDocumentReviewQueue,
}))

vi.mock('../../waves/api/waveApi', () => ({
  listWaves: mocks.listWaves,
}))

describe('DocumentReviewListView', () => {
  beforeEach(() => {
    Object.values(mocks).forEach((fn) => fn.mockReset())
    mocks.listWaves.mockResolvedValue({
      data: [],
      meta: { total: 0, page: 1, limit: 100 },
    })
    mocks.getDocumentReviewQueue.mockResolvedValue({
      data: [
        {
          applicationId: 'app-1',
          applicantName: 'Aisyah Putri',
          registrationNumber: 'PPDB-2026-0010',
          waveName: 'Gelombang 1',
          status: 'SUBMITTED',
          submittedAt: '2026-05-10T08:00:00Z',
          revisionNote: null,
          summary: {
            approved: 1,
            rejected: 0,
            pending: 2,
            missing: 0,
            total: 3,
          },
        },
      ],
      meta: {
        counts: { waiting: 5, revision: 2, done: 9 },
        total: 1,
        page: 1,
        limit: 10,
        totalPages: 1,
      },
    })
  })

  it('syncs tab from URL query, displays meta.counts badges, and renders review rows', async () => {
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/admin/document-reviews', component: DocumentReviewListView },
        {
          path: '/admin/document-reviews/:applicationId',
          component: { template: '<div />' },
        },
      ],
    })
    await router.push('/admin/document-reviews?tab=waiting')
    await router.isReady()

    const Host = defineComponent({
      components: { TooltipProvider, DocumentReviewListView },
      template: '<TooltipProvider><DocumentReviewListView /></TooltipProvider>',
    })
    const wrapper = mount(Host, {
      global: { plugins: [[VueQueryPlugin, { queryClient }], router] },
    })
    await flushPromises()

    expect(mocks.getDocumentReviewQueue).toHaveBeenCalledWith(
      expect.objectContaining({ tab: 'waiting' }),
    )
    expect(wrapper.text()).toContain('Aisyah Putri')
    expect(wrapper.text()).toContain('Menunggu')
    expect(wrapper.text()).toContain('5')
    expect(wrapper.text()).toContain('Perlu perbaikan')
    expect(wrapper.text()).toContain('2')
    expect(wrapper.text()).toContain('Selesai')
    expect(wrapper.text()).toContain('9')
  }, 15_000)
})
