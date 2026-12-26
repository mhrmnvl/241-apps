// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { h } from 'vue'
import { examEventService } from '../services/examEventService'
import EventRoomSummaryView from './EventRoomSummaryView.vue'

vi.mock('vue-router', () => ({ useRouter: () => ({ push: vi.fn() }) }))
vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => false }),
}))
vi.mock('@mts241alikhlash/web-shared/composables/useBreadcrumbs', () => ({
  useBreadcrumbs: () => undefined,
}))

const event = { id: 'e1', name: 'ASAS Ganjil', status: 'ACTIVE' }

async function mountView() {
  const wrapper = mount(TooltipProvider, {
    slots: {
      default: () =>
        h(EventRoomSummaryView, {
          title: 'Ruang Ujian',
          detailBase: '/exam/rooms-setup',
        }),
    },
    global: { stubs: { AcademicPeriodFilter: true } },
  })
  await flushPromises()
  return wrapper
}

describe('EventRoomSummaryView', () => {
  beforeEach(() => {
    vi.spyOn(examEventService, 'loadAllEvents').mockResolvedValue({
      success: true,
      data: [event] as never,
    })
  })

  it('lists the exam periods with their rooms', async () => {
    vi.spyOn(examEventService, 'loadRooms').mockResolvedValue({
      success: true,
      data: [],
    })

    const wrapper = await mountView()

    expect(wrapper.text()).toContain('ASAS Ganjil')
  })

  it('offers a retry instead of a period without rooms when the rooms fail to load', async () => {
    const rooms = vi
      .spyOn(examEventService, 'loadRooms')
      .mockResolvedValueOnce({ success: false, error: 'gangguan' })
      .mockResolvedValue({ success: true, data: [] })

    const wrapper = await mountView()
    expect(wrapper.text()).not.toContain('ASAS Ganjil')
    await wrapper.get('[role="alert"] button').trigger('click')
    await flushPromises()

    expect(rooms).toHaveBeenCalledTimes(2)
    expect(wrapper.text()).toContain('ASAS Ganjil')
  })
})
