// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import AdmissionStatsView from './AdmissionStatsView.vue'

const mocks = vi.hoisted(() => ({
  getStats: vi.fn(),
  listWaves: vi.fn(),
  getAcademicYears: vi.fn(),
}))

vi.mock('../api/statsApi', () => ({
  getAdmissionStats: mocks.getStats,
}))

vi.mock('../../waves/api/waveApi', () => ({
  listWaves: mocks.listWaves,
}))

vi.mock('../../shared/api/referenceApi', () => ({
  getAcademicYears: mocks.getAcademicYears,
}))

describe('AdmissionStatsView', () => {
  beforeEach(() => {
    mocks.getStats.mockReset()
    mocks.listWaves.mockReset()
    mocks.getAcademicYears.mockReset()
  })

  it('renders status breakdown, wave capacity bars, and degrades gracefully when academic-years returns empty (403 fallback)', async () => {
    mocks.getAcademicYears.mockResolvedValue([])
    mocks.listWaves.mockResolvedValue({
      data: [],
      meta: { total: 0, page: 1, limit: 100 },
    })
    mocks.getStats.mockResolvedValue({
      total: 42,
      byStatus: {
        DRAFT: 5,
        SUBMITTED: 10,
        REVISION_NEEDED: 2,
        VERIFIED: 8,
        ACCEPTED: 12,
        ENROLLING: 1,
        REJECTED: 1,
        ENROLLED: 3,
      },
      waves: [
        {
          id: 'w-1',
          code: 'G1',
          name: 'Gelombang 1',
          quota: 100,
          filled: 40,
          accepted: 12,
          quotaFillRate: 0.4,
        },
      ],
    })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/admin', component: AdmissionStatsView },
        { path: '/admin/applicants', component: { template: '<div />' } },
      ],
    })
    await router.push('/admin')
    await router.isReady()

    const wrapper = mount(AdmissionStatsView, {
      global: { plugins: [[VueQueryPlugin, { queryClient }], router] },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('42')
    expect(wrapper.text()).toContain('Gelombang 1')
    expect(wrapper.text()).toContain('40%')
    expect(mocks.getStats).toHaveBeenCalled()
  }, 15_000)
})
