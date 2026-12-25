// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { expect, it, vi } from 'vitest'
import { approvalService } from '../services/approvalService'
import ApprovalListView from './ApprovalListView.vue'

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))
vi.mock('../services/approvalService', () => ({
  approvalService: { listPending: vi.fn() },
}))

it('keeps numbering and totals across pages of waiting approvals', async () => {
  vi.mocked(approvalService.listPending).mockResolvedValue({
    data: [
      {
        id: 'apr-41',
        referenceId: 'loan-41',
        workflowId: 'wf-1',
        statusId: 'st-1',
        currentStepSequence: 1,
        logs: [],
        createdAt: '2026-04-01T00:00:00Z',
        updatedAt: '2026-04-01T00:00:00Z',
      },
    ],
    meta: { total: 141, page: 3, limit: 20 },
  })
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/', component: { template: '<div />' } }],
  })
  await router.push('/?page=3')
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(ApprovalListView, {
    global: { plugins: [router, [VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()

  expect(approvalService.listPending).toHaveBeenCalledWith({
    page: 3,
    limit: expect.any(Number) as number,
  })
  const limit =
    vi.mocked(approvalService.listPending).mock.calls[0]?.[0].limit ?? 0
  expect(wrapper.find('tbody td').text()).toBe(String(2 * limit + 1))
  expect(wrapper.text()).toContain('141')
  wrapper.unmount()
})
