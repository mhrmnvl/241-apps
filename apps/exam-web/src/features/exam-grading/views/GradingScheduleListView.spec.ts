// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { defineComponent, ref } from 'vue'
import GradingScheduleListView from './GradingScheduleListView.vue'
import type { GradingSchedule } from '../types'
import { rowActionProps } from '@/test/dataTableCards'

const { refresh, permissions, push } = vi.hoisted(() => ({
  refresh: vi.fn(),
  permissions: new Set<string>(),
  push: vi.fn(),
}))
const listState = {
  schedules: ref<GradingSchedule[]>([]),
  totalItems: ref(0),
  loading: ref(false),
  listError: ref<string | null>(null),
}

vi.mock('vue-router', () => ({
  useRouter: () => ({ push }),
  useRoute: () => ({ meta: { category: 'NON_EXAM' }, params: {} }),
}))
vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({
    hasPermission: (code: string) => permissions.has(code),
  }),
}))
vi.mock('../composables/useGradingLists', () => ({
  useGradingSchedules: () => ({ ...listState, refresh }),
  useEventGradingSchedules: () => ({
    events: ref([]),
    eventId: ref(''),
    schedules: ref([]),
    totalItems: ref(0),
    loading: ref(false),
    listError: ref(null),
    refresh: vi.fn(),
    schedulesOf: () => [],
  }),
  compareClassroom: (left: string | null, right: string | null) =>
    (left ?? '').localeCompare(right ?? '', 'id', { numeric: true }),
}))
vi.mock(
  '@/features/exam-schedule/components/MakeupParticipantsDialog.vue',
  () => ({
    default: defineComponent({
      name: 'MakeupParticipantsDialogStub',
      props: { open: Boolean, scheduleId: String, title: String },
      template:
        '<div data-test="participants-dialog" :data-schedule="scheduleId" />',
    }),
  }),
)

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const button = defineComponent({
  props: { variant: String, disabled: Boolean },
  template: '<button :disabled="disabled"><slot /></button>',
})

const schedule = (
  overrides: Partial<GradingSchedule> = {},
): GradingSchedule => ({
  id: 's1',
  title: 'UTS Matematika',
  packageId: 'p1',
  durationMinutes: 90,
  kind: 'REGULAR',
  makeupOfId: null,
  subjectId: 'sub',
  classroomId: 'c1',
  classroomName: 'VII A',
  semesterId: 'sem',
  type: 'DAILY',
  category: 'NON_EXAM',
  startsAt: '2026-11-02T01:00:00.000Z',
  endsAt: '2026-11-02T04:00:00.000Z',
  sessions: 0,
  awaitingGrading: 0,
  graded: 0,
  ...overrides,
})

const stubs = {
  Button: button,
  Card: passthrough,
  Tooltip: passthrough,
  TooltipTrigger: passthrough,
  TooltipContent: passthrough,
}

type Host = Pick<VueWrapper, 'findAll' | 'find' | 'get' | 'findComponent'>

const labelsOf = (row: GradingSchedule, wrapper: Host) =>
  (rowActionProps(wrapper, row).items ?? []).map((item) => item.label)

describe('GradingScheduleListView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    permissions.clear()
    permissions.add('exam-grading.read')
    permissions.add('exam-grading.grade')
    listState.schedules.value = [schedule()]
    listState.totalItems.value = 1
  })

  it('opens the participants of a makeup', async () => {
    const makeup = schedule({ id: 'm1', kind: 'MAKEUP' })
    listState.schedules.value = [makeup]
    const wrapper = mount(GradingScheduleListView, { global: { stubs } })
    await flushPromises()

    const items = rowActionProps(wrapper, makeup).items ?? []
    items.find((item) => item.label === 'Peserta')!.onClick()
    await flushPromises()

    expect(
      wrapper
        .get('[data-test="participants-dialog"]')
        .attributes('data-schedule'),
    ).toBe('m1')
    wrapper.unmount()
  })

  it('offers no Susulan on an exam, neither to the exam committee nor to a teacher', async () => {
    const exam = schedule({ id: 'e1', type: 'MIDTERM', category: 'EXAM' })
    listState.schedules.value = [exam]
    const teacherView = mount(GradingScheduleListView, { global: { stubs } })
    await flushPromises()
    expect(labelsOf(exam, teacherView)).toEqual([])
    teacherView.unmount()

    permissions.clear()
    permissions.add('exam-events.manage')
    permissions.add('exam-grading.read')
    const committeeView = mount(GradingScheduleListView, { global: { stubs } })
    await flushPromises()
    expect(labelsOf(exam, committeeView)).toEqual([])
    committeeView.unmount()
  })

  it('offers neither action without the grading permissions', async () => {
    permissions.clear()
    const wrapper = mount(GradingScheduleListView, { global: { stubs } })
    await flushPromises()

    expect(labelsOf(schedule(), wrapper)).toEqual([])
    wrapper.unmount()
  })

  it('shows Peserta on makeup rows and no Susulan for exam-grading.read-all', async () => {
    permissions.clear()
    permissions.add('exam-grading.read-all')
    const makeup = schedule({ id: 'm1', kind: 'MAKEUP' })
    listState.schedules.value = [schedule(), makeup]
    const wrapper = mount(GradingScheduleListView, { global: { stubs } })
    await flushPromises()

    expect(labelsOf(schedule(), wrapper)).toEqual([])
    expect(labelsOf(makeup, wrapper)).toEqual(['Peserta'])
    wrapper.unmount()
  })
})
