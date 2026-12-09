// @vitest-environment happy-dom
import { defineComponent } from 'vue'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { clearanceService } from '../services/clearanceService'
import { useClearance } from './useClearance'

function mountClearance() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  let state!: ReturnType<typeof useClearance>

  const Host = defineComponent({
    setup() {
      state = useClearance()
      return () => null
    },
  })

  const wrapper = mount(Host, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
    },
  })
  return { wrapper, state }
}

describe('useClearance', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  it('clears isPending when classrooms list is empty and refetches references on refetch()', async () => {
    const listSemesters = vi
      .spyOn(clearanceService, 'listSemesters')
      .mockResolvedValue([{ id: 'sem-1', name: 'Ganjil 2026', isActive: true }])
    const listClassrooms = vi
      .spyOn(clearanceService, 'listClassrooms')
      .mockResolvedValue([])
    const getClassroom = vi.spyOn(clearanceService, 'getClassroom')

    const { wrapper, state } = mountClearance()
    await flushPromises()

    expect(state.isPending.value).toBe(false)
    expect(state.selectedSemesterId.value).toBe('sem-1')
    expect(getClassroom).not.toHaveBeenCalled()

    await state.refetch()
    expect(listSemesters).toHaveBeenCalledTimes(2)
    expect(listClassrooms).toHaveBeenCalledTimes(2)

    wrapper.unmount()
  })
})
