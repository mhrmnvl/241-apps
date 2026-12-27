// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { finesService } from '../services/finesService'
import CollectedFinesBar from './CollectedFinesBar.vue'

function mountBar() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(CollectedFinesBar, {
    global: { plugins: [[VueQueryPlugin, { queryClient }]] },
  })
}

describe('CollectedFinesBar', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    vi.useFakeTimers({
      toFake: ['Date'],
      now: new Date('2026-12-27T03:00:00Z'),
    })
  })
  afterEach(() => {
    vi.useRealTimers()
  })

  it('shows what was paid since the first day of this month', async () => {
    const collected = vi
      .spyOn(finesService, 'collected')
      .mockResolvedValue({ fineCount: 3, totalRupiah: 12_500 })
    const wrapper = mountBar()
    await flushPromises()

    expect(collected).toHaveBeenCalledWith({
      fromDate: '2026-12-01',
      toDate: '2026-12-27',
    })
    expect(wrapper.text()).toMatch(/Rp\s?12\.500/)
    expect(wrapper.text()).toContain('3 denda')
  })

  it('says so when the sum cannot be loaded', async () => {
    vi.spyOn(finesService, 'collected').mockRejectedValue(new Error('offline'))
    const wrapper = mountBar()
    await flushPromises()

    expect(wrapper.get('[role="alert"]').text()).toContain('belum dapat dimuat')
    expect(wrapper.text()).not.toMatch(/Rp/)
  })
})
