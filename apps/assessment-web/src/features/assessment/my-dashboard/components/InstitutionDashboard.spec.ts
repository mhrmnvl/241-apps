// @vitest-environment happy-dom
import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import InstitutionDashboard from './InstitutionDashboard.vue'

const getInstitutionDashboardMock = vi.fn()

vi.mock('../api/myDashboardApi', () => ({
  myDashboardApi: {
    getInstitutionDashboard: () => getInstitutionDashboardMock(),
  },
}))

describe('InstitutionDashboard', () => {
  it('renders error markers when institution query fails', async () => {
    getInstitutionDashboardMock.mockRejectedValue(new Error('network'))
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const wrapper = mount(InstitutionDashboard, {
      global: { plugins: [[VueQueryPlugin, { queryClient }]] },
    })
    await flushPromises()
    expect(wrapper.findAll('[data-testid="card-error"]')).toHaveLength(3)
  })
})
