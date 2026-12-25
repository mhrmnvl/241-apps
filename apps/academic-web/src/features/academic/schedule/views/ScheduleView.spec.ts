// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { AppCombobox } from '@mts241alikhlash/ui'

const mocks = vi.hoisted(() => ({
  getMySchedules: vi.fn(),
  listByClassroom: vi.fn(),
  listClassrooms: vi.fn(),
  query: {},
}))

vi.mock('vue-router', () => ({
  useRoute: () => ({ query: mocks.query, meta: {} }),
}))
vi.mock('@/features/academic/classroom', () => ({
  classroomApi: { list: mocks.listClassrooms },
}))
vi.mock('@/features/academic/lesson', () => ({
  lessonApi: {
    getMySchedules: mocks.getMySchedules,
    listByClassroom: mocks.listByClassroom,
  },
}))
vi.mock('@/features/academic/time-slot', async () => ({
  timeSlotApi: {},
  WEEK_DAYS: (await import('@/features/academic/time-slot/constants'))
    .WEEK_DAYS,
}))

import ScheduleView from './ScheduleView.vue'

function lesson(subject: string) {
  const timeSlot = {
    id: 'slot-1',
    name: '1',
    startTime: '07:00',
    endTime: '07:40',
    order: 1,
  }
  return {
    day: 'MONDAY',
    timeSlotId: timeSlot.id,
    timeSlot,
    teachingAssignment: {
      subject: { name: subject },
      classroom: { code: '7A' },
    },
  }
}

function mountView(permissions: string[]) {
  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser({
    id: 'u1',
    username: 'guru',
    isActive: true,
    name: 'Guru',
    roles: [],
    permissions,
  })
  return mount(ScheduleView, { global: { plugins: [pinia] } })
}

beforeEach(() => {
  vi.resetAllMocks()
  mocks.query = {}
  mocks.listClassrooms.mockResolvedValue([
    { id: 'c1', code: '7A' },
    { id: 'c2', code: '7B' },
  ])
})

describe('ScheduleView', () => {
  it('tells a failed personal schedule from an empty one and retries it', async () => {
    mocks.getMySchedules.mockRejectedValueOnce(new Error('offline'))
    const wrapper = mountView([
      'schedules.read-own',
      'schedules.read',
      'classrooms.read',
    ])
    await flushPromises()

    expect(wrapper.text()).toContain('Jadwal belum bisa dimuat')
    expect(wrapper.text()).not.toContain('belum diatur')

    mocks.getMySchedules.mockResolvedValue({ teaching: [], classroom: [] })
    await wrapper.get('[role="alert"] button').trigger('click')
    await flushPromises()

    expect(wrapper.find('[role="alert"]').exists()).toBe(false)
    expect(wrapper.text()).toContain('Pilih kelas untuk melihat jadwal')
  })

  it('retries the chosen class after its schedule failed', async () => {
    mocks.query = { classroomId: 'c1' }
    mocks.listByClassroom.mockRejectedValueOnce(new Error('offline'))
    const wrapper = mountView(['schedules.read', 'classrooms.read'])
    await flushPromises()
    expect(wrapper.find('[role="alert"]').exists()).toBe(true)

    mocks.listByClassroom.mockResolvedValue([])
    await wrapper.get('[role="alert"] button').trigger('click')
    await flushPromises()

    expect(mocks.listByClassroom).toHaveBeenCalledTimes(2)
    expect(wrapper.text()).toContain('Jadwal kelas ini belum diatur.')
  })

  it('lets a person who may only read schedules choose a class', async () => {
    mocks.listByClassroom.mockResolvedValue([lesson('Fikih')])
    const wrapper = mountView(['schedules.read', 'classrooms.read'])
    await flushPromises()

    const picker = wrapper.getComponent(AppCombobox)
    expect(picker.props('options')).toHaveLength(2)
    picker.vm.$emit('update:modelValue', 'c2')
    await flushPromises()

    expect(mocks.listByClassroom).toHaveBeenCalledExactlyOnceWith('c2')
    expect(wrapper.text()).toContain('Fikih')
  })

  it('lets a teacher go from the own schedule to the schedule of a class', async () => {
    mocks.getMySchedules.mockResolvedValue({
      teaching: [lesson('Akidah')],
      classroom: [],
    })
    mocks.listByClassroom.mockResolvedValue([lesson('Fikih')])
    const wrapper = mountView([
      'schedules.read-own',
      'schedules.read',
      'schedules.update',
      'classrooms.read',
    ])
    await flushPromises()
    expect(wrapper.text()).toContain('Jadwal Mengajar')
    expect(wrapper.text()).toContain('Akidah')

    wrapper.getComponent(AppCombobox).vm.$emit('update:modelValue', 'c1')
    await flushPromises()

    expect(wrapper.text()).toContain('Jadwal Pelajaran')
    expect(wrapper.text()).toContain('Fikih')
    expect(wrapper.text()).not.toContain('Akidah')
  })
})
