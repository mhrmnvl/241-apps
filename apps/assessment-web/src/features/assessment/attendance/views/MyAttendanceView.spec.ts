// @vitest-environment happy-dom
import { h } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { attendanceApi } from '../api/attendanceApi'
import MyAttendanceView from './MyAttendanceView.vue'

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn(), info: vi.fn() },
}))

vi.mock('../api/attendanceApi', () => ({
  attendanceApi: {
    listMyAttendances: vi.fn(),
  },
}))

const mockedListMine = vi.mocked(attendanceApi.listMyAttendances)

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(
    {
      render: () => h(TooltipProvider, null, () => h(MyAttendanceView)),
    },
    {
      global: {
        plugins: [[VueQueryPlugin, { queryClient }]],
        stubs: {
          DialogPortal: { template: '<div><slot /></div>' },
        },
      },
    },
  )
}

describe('MyAttendanceView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('renders monthly summary and opens detail dialog cleanly without schedule.timeSlot', async () => {
    const now = new Date()
    const y = now.getFullYear()
    const m = String(now.getMonth() + 1).padStart(2, '0')
    const dateStr = `${y}-${m}-10`

    mockedListMine.mockResolvedValue([
      {
        id: 'att-1',
        enrollmentId: 'enr-1',
        scheduleId: 'sch-1',
        date: dateStr,
        status: 'LATE',
        note: 'Hujan deras',
        schedule: {
          id: 'sch-1',
          teachingAssignmentId: 'ta-1',
          timeSlotId: 'ts-1',
        },
      },
    ])

    const wrapper = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('Terlambat')
    expect(wrapper.text()).toContain('Hujan deras')

    const dayCell = wrapper.find(`[data-date="${dateStr}"]`)
    expect(dayCell.exists()).toBe(true)
    await dayCell.trigger('click')
    await flushPromises()

    expect(wrapper.text()).toContain('Detail Kehadiran')
    expect(wrapper.text()).toContain('Hujan deras')
  })
})
