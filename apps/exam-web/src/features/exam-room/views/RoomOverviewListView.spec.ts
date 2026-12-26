// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import RoomOverviewListView from './RoomOverviewListView.vue'

const { push, replace, loadReports, loadOverview, loadAllEvents, permissions } =
  vi.hoisted(() => ({
    push: vi.fn(),
    replace: vi.fn(),
    loadReports: vi.fn(),
    loadOverview: vi.fn(),
    loadAllEvents: vi.fn(),
    permissions: new Set<string>(),
  }))

vi.mock('vue-router', () => ({
  useRouter: () => ({ push, replace }),
  useRoute: () => ({ params: {} }),
}))
vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: (code: string) => permissions.has(code) }),
}))
vi.mock('@mts241alikhlash/web-shared/composables/useBreadcrumbs', () => ({
  useBreadcrumbs: vi.fn(),
}))
vi.mock('../services/examRoomService', () => ({
  examRoomService: { loadReports, loadOverview },
}))
vi.mock('@/features/exam-event/services/examEventService', () => ({
  examEventService: { loadAllEvents },
}))

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const stubs = {
  Card: passthrough,
  CardHeader: passthrough,
  CardTitle: passthrough,
  CardContent: passthrough,
  CardFooter: passthrough,
  Alert: passthrough,
  AlertDescription: passthrough,
  BackButton: passthrough,
  Button: passthrough,
  MyAssignedRoomsTable: defineComponent({
    props: { rows: Array, loading: Boolean },
    template: '<div data-test="my-rooms" :data-count="rows?.length ?? 0" />',
  }),
  RoomDrilldownTable: defineComponent({
    template: '<div data-test="drilldown" />',
  }),
  RoomOverviewRoomTable: passthrough,
}

const sampleSlot = (roomId: string, slotId: string, code: string) => ({
  roomId,
  roomCode: code,
  roomName: `Ruang ${code}`,
  slotId,
  startsAt: '2026-12-19T01:00:00.000Z',
  endsAt: '2026-12-19T03:00:00.000Z',
  status: 'DRAFT',
  registeredCount: 24,
  reportId: null,
  hasAttachment: false,
  attachmentName: null,
  subjectNames: ['Matematika'],
  supervisorName: 'Pengawas',
})

describe('RoomOverviewListView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    permissions.clear()
    loadAllEvents.mockResolvedValue({ success: true, data: [] })
    loadOverview.mockResolvedValue({ success: true, data: [] })
    loadReports.mockResolvedValue({ success: true, data: [] })
  })

  it('redirects a supervisor with a single assigned room straight to monitoring detail', async () => {
    permissions.add('exam-rooms.supervise')
    loadReports.mockResolvedValue({
      success: true,
      data: [sampleSlot('r1', 'slot1', 'R01')],
    })

    const wrapper = mount(RoomOverviewListView, { global: { stubs } })
    await flushPromises()

    expect(loadAllEvents).not.toHaveBeenCalled()
    expect(replace).toHaveBeenCalledWith({
      path: '/exam/rooms/r1',
      query: { slot: 'slot1' },
    })
    wrapper.unmount()
  })

  it('shows the flat assigned rooms table directly when a technician guards 2 rooms', async () => {
    permissions.add('exam-rooms.technician')
    loadReports.mockResolvedValue({
      success: true,
      data: [
        sampleSlot('r1', 'slot1', 'R01'),
        sampleSlot('r2', 'slot2', 'R02'),
      ],
    })

    const wrapper = mount(RoomOverviewListView, { global: { stubs } })
    await flushPromises()

    expect(loadAllEvents).not.toHaveBeenCalled()
    expect(replace).not.toHaveBeenCalled()
    expect(wrapper.get('[data-test="my-rooms"]').attributes('data-count')).toBe(
      '2',
    )
    expect(wrapper.find('[data-test="drilldown"]').exists()).toBe(false)
    wrapper.unmount()
  })

  it('says so when the state of the rooms cannot be loaded', async () => {
    permissions.add('exam-rooms.read-all')
    loadAllEvents.mockResolvedValueOnce({ success: false, error: 'Ditolak.' })
    loadOverview.mockResolvedValue({ success: false, error: 'Layanan mati.' })

    const wrapper = mount(RoomOverviewListView, { global: { stubs } })
    await flushPromises()

    expect(wrapper.get('[role="alert"]').text()).toContain('Layanan mati.')
    wrapper.unmount()
  })

  it('keeps the full period drilldown for operators with exam-rooms.read-all', async () => {
    permissions.add('exam-rooms.read-all')

    const wrapper = mount(RoomOverviewListView, { global: { stubs } })
    await flushPromises()

    expect(loadAllEvents).toHaveBeenCalled()
    expect(wrapper.find('[data-test="drilldown"]').exists()).toBe(true)
    expect(wrapper.find('[data-test="my-rooms"]').exists()).toBe(false)
    wrapper.unmount()
  })
})
