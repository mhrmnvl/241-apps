// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent, ref } from 'vue'
import GradingScheduleListView from './GradingScheduleListView.vue'
import type { GradingSchedule } from '../types'

const { push, params } = vi.hoisted(() => ({
  push: vi.fn(),
  params: { value: {} },
}))

const schedule = (overrides: Partial<GradingSchedule>): GradingSchedule => ({
  id: 's1',
  title: 'Fiqih',
  packageId: 'p1',
  durationMinutes: 75,
  kind: 'REGULAR',
  makeupOfId: null,
  subjectId: 'sub',
  classroomId: 'c1',
  classroomName: 'Kelas 7-A',
  semesterId: 'sem',
  type: 'FINAL',
  category: 'EXAM',
  startsAt: '2026-11-23T01:30:00.000Z',
  endsAt: '2026-11-23T02:45:00.000Z',
  sessions: 3,
  awaitingGrading: 1,
  graded: 2,
  ...overrides,
})

const all = [
  schedule({ id: 'a', title: 'Fiqih', classroomName: 'Kelas 9-A' }),
  schedule({ id: 'b', title: 'Fiqih', classroomName: 'Kelas 7-B' }),
  schedule({ id: 'c', title: 'Fiqih', classroomName: 'Kelas 8-A' }),
  schedule({ id: 'd', title: 'Fiqih', classroomName: 'Kelas 7-A' }),
  schedule({
    id: 'e',
    title: 'Bahasa Arab',
    classroomName: 'Kelas 7-A',
    startsAt: '2026-11-23T00:00:00.000Z',
    endsAt: '2026-11-23T01:15:00.000Z',
  }),
]

vi.mock('vue-router', () => ({
  useRouter: () => ({ push }),
  useRoute: () => ({ meta: { category: 'EXAM' }, params: params.value }),
}))
vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({ hasPermission: () => true }),
}))
vi.mock('../composables/useGradingLists', () => ({
  useGradingSchedules: () => ({
    schedules: ref([]),
    totalItems: ref(0),
    loading: ref(false),
    listError: ref(null),
    refresh: vi.fn(),
  }),
  useEventGradingSchedules: () => ({
    events: ref([
      {
        id: 'late',
        name: 'UAS',
        startsAt: '2026-11-30T00:00:00.000Z',
        endsAt: '2026-12-01T00:00:00.000Z',
      },
      {
        id: 'e1',
        name: 'UTS',
        startsAt: '2026-11-23T00:00:00.000Z',
        endsAt: '2026-11-24T00:00:00.000Z',
      },
    ]),
    eventId: ref('e1'),
    schedules: ref([]),
    totalItems: ref(0),
    loading: ref(false),
    listError: ref(null),
    refresh: vi.fn(),
    schedulesOf: (id: string) => (id === 'e1' ? all : []),
  }),
  compareClassroom: (left: string | null, right: string | null) =>
    (left ?? '').localeCompare(right ?? '', 'id', { numeric: true }),
}))

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const button = defineComponent({
  props: { variant: String, disabled: Boolean },
  template: '<button :disabled="disabled"><slot /></button>',
})
const stubs = {
  Button: button,
  Card: passthrough,
  Tooltip: passthrough,
  TooltipTrigger: passthrough,
  TooltipContent: passthrough,
}

const firstColumn = (wrapper: ReturnType<typeof mount>) =>
  wrapper.findAll('[data-slot="data-table-cards"] li').map((row) => row.text())

describe('GradingScheduleListView for Ujian', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    params.value = {}
  })

  it('starts with the list of exam periods, newest first', async () => {
    const wrapper = mount(GradingScheduleListView, { global: { stubs } })
    await flushPromises()

    const rows = firstColumn(wrapper)
    expect(rows).toHaveLength(2)
    expect(rows[0]).toContain('UAS')
    expect(rows[1]).toContain('UTS')
    wrapper.unmount()
  })

  it('lists the subjects of the period by latest time', async () => {
    params.value = { eventId: 'e1' }
    const wrapper = mount(GradingScheduleListView, { global: { stubs } })
    await flushPromises()

    const rows = firstColumn(wrapper)
    expect(rows).toHaveLength(2)
    expect(rows[0]).toContain('Fiqih')
    expect(rows[1]).toContain('Bahasa Arab')
    wrapper.unmount()
  })

  it('shows whether a subject is graded, partly graded or not started', async () => {
    all.push(
      schedule({
        id: 'x',
        title: 'Tauhid',
        sessions: 10,
        awaitingGrading: 0,
        graded: 10,
        startsAt: '2026-11-24T00:00:00.000Z',
        endsAt: '2026-11-24T01:15:00.000Z',
      }),
      schedule({
        id: 'y',
        title: 'Nahwu',
        sessions: 10,
        awaitingGrading: 10,
        graded: 0,
        startsAt: '2026-11-25T00:00:00.000Z',
        endsAt: '2026-11-25T01:15:00.000Z',
      }),
    )
    params.value = { eventId: 'e1' }
    const wrapper = mount(GradingScheduleListView, { global: { stubs } })
    await flushPromises()

    const rows = firstColumn(wrapper)
    all.splice(all.length - 2, 2)
    expect(rows.find((row) => row.includes('Tauhid'))).toContain('Selesai')
    expect(rows.find((row) => row.includes('Nahwu'))).toContain('Belum dinilai')
    expect(rows.find((row) => row.includes('Fiqih'))).toContain('Sebagian')
    wrapper.unmount()
  })

  it('sorts the subjects by the clicked column and restores the order on the third click', async () => {
    all.push(
      schedule({
        id: 'x',
        title: 'Tauhid',
        sessions: 10,
        awaitingGrading: 0,
        graded: 10,
        startsAt: '2026-11-24T00:00:00.000Z',
        endsAt: '2026-11-24T01:15:00.000Z',
      }),
      schedule({
        id: 'y',
        title: 'Nahwu',
        sessions: 10,
        awaitingGrading: 10,
        graded: 0,
        startsAt: '2026-11-25T00:00:00.000Z',
        endsAt: '2026-11-25T01:15:00.000Z',
      }),
    )
    params.value = { eventId: 'e1' }
    const wrapper = mount(GradingScheduleListView, { global: { stubs } })
    await flushPromises()
    const names = () =>
      wrapper.findAll('tbody tr').map((row) => row.find('td').text())
    const awaiting = () =>
      wrapper
        .findAll('th button')
        .find((b) => b.text().includes('Perlu Dinilai'))!

    expect(names()).toEqual(['Nahwu', 'Tauhid', 'Fiqih', 'Bahasa Arab'])
    await awaiting().trigger('click')
    expect(names()[0]).toBe('Tauhid')
    await awaiting().trigger('click')
    expect(names()[0]).toBe('Nahwu')
    await awaiting().trigger('click')
    expect(names()).toEqual(['Nahwu', 'Tauhid', 'Fiqih', 'Bahasa Arab'])
    all.splice(all.length - 2, 2)
    wrapper.unmount()
  })

  it('merges classes of one subject that start together but end at different times', async () => {
    all.push(
      schedule({
        id: 'f',
        title: 'Fiqih',
        classroomName: 'Kelas 9-B',
        endsAt: '2026-11-23T03:05:00.000Z',
      }),
    )
    params.value = { eventId: 'e1' }
    const wrapper = mount(GradingScheduleListView, { global: { stubs } })
    await flushPromises()

    const rows = firstColumn(wrapper)
    all.pop()
    expect(rows).toHaveLength(2)
    expect(rows[0]).toContain('Fiqih')
    const clock = (iso: string) => {
      const date = new Date(iso)
      const pad = (value: number) => String(value).padStart(2, '0')
      return `${pad(date.getHours())}:${pad(date.getMinutes())}`
    }
    expect(rows[0]).toContain(
      `${clock('2026-11-23T01:30:00.000Z')} - ${clock('2026-11-23T03:05:00.000Z')}`,
    )
    wrapper.unmount()
  })

  it('lists the grades of a subject from the lowest grade', async () => {
    params.value = {
      eventId: 'e1',
      subjectId: '2026-11-23T01:30:00.000Z-fiqih',
    }
    const wrapper = mount(GradingScheduleListView, { global: { stubs } })
    await flushPromises()

    const rows = firstColumn(wrapper)
    expect(rows).toHaveLength(3)
    expect(rows.map((row) => /Tingkat [IVX]+/.exec(row)?.[0])).toEqual([
      'Tingkat VII',
      'Tingkat VIII',
      'Tingkat IX',
    ])
    wrapper.unmount()
  })

  it('lists the classes of a grade in name order', async () => {
    params.value = {
      eventId: 'e1',
      subjectId: '2026-11-23T01:30:00.000Z-fiqih',
      gradeId: '7',
    }
    const wrapper = mount(GradingScheduleListView, { global: { stubs } })
    await flushPromises()

    const rows = firstColumn(wrapper)
    expect(rows).toHaveLength(2)
    expect(rows.map((row) => /Kelas \d-[AB]/.exec(row)?.[0])).toEqual([
      'Kelas 7-A',
      'Kelas 7-B',
    ])
    wrapper.unmount()
  })
})
