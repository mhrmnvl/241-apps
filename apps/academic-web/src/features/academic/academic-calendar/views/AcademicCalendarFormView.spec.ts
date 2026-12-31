// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { Select } from '@mts241alikhlash/ui/select'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import type { CalendarEventData } from '../types'

const calendars = vi.hoisted(() => ({
  list: vi.fn(),
  getById: vi.fn(),
  create: vi.fn(),
  update: vi.fn(),
}))
vi.mock('../api/academicCalendarApi', () => ({
  academicCalendarApi: calendars,
}))
vi.mock('@/features/academic/academic-calendar-type', () => ({
  academicCalendarTypeApi: {
    list: () =>
      Promise.resolve([
        { id: 'holiday', name: 'Libur', isHoliday: true, isActive: true },
        { id: 'meeting', name: 'Rapat', isHoliday: false, isActive: true },
      ]),
  },
}))
vi.mock('@/features/academic/academic-year', async () => {
  const { ref } = await import('vue')
  return {
    useAcademicYears: () => ({
      academicYears: ref([{ id: 'ay-1', name: '2026/2027', isActive: true }]),
    }),
  }
})
vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))

import { academicCalendarRoutes } from '../routes'
import AcademicCalendarFormView from './AcademicCalendarFormView.vue'

const MEETING: CalendarEventData = {
  id: 'cal-1',
  academicYearId: 'ay-1',
  semesterId: null,
  title: 'Rapat Guru',
  typeId: 'meeting',
  startDate: '2026-12-16',
  endDate: '2026-12-16',
  startTime: null,
  endTime: null,
  description: null,
  academicYear: { id: 'ay-1', name: '2026/2027', isActive: true },
  semester: null,
  type: { id: 'meeting', name: 'Rapat' },
  classrooms: [],
  isPublic: false,
}

async function openForm(address: string) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: academicCalendarRoutes,
  })
  await router.push(address)
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(
    () => h(TooltipProvider, null, () => h(AcademicCalendarFormView)),
    { global: { plugins: [router, [VueQueryPlugin, { queryClient }]] } },
  )
  await flushPromises()
  return {
    wrapper,
    isOn: () => wrapper.find('[role="switch"][aria-checked="true"]').exists(),
    press: () => wrapper.find('[role="switch"]').trigger('click'),
    save: async () => {
      await wrapper.find('form').trigger('submit')
      await flushPromises()
    },
    chooseType: async (id: string) => {
      wrapper.findComponent(Select).vm.$emit('update:modelValue', id)
      await flushPromises()
    },
  }
}

const CREATE = '/academic/education-calendar/manage/create'
const EDIT = '/academic/education-calendar/manage/cal-1/edit'

describe('AcademicCalendarFormView: the mark for the site', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    calendars.getById.mockResolvedValue(MEETING)
    calendars.update.mockResolvedValue(MEETING)
  })

  it('says who can read a marked entry', async () => {
    const { wrapper } = await openForm(CREATE)
    expect(wrapper.text()).toContain('Tampilkan di situs madrasah')
    expect(wrapper.text()).toContain('semua orang di internet')
  })

  it('starts on for a new holiday and off for any other type', async () => {
    const form = await openForm(CREATE)
    expect(form.isOn()).toBe(false)
    await form.chooseType('holiday')
    expect(form.isOn()).toBe(true)
    await form.chooseType('meeting')
    expect(form.isOn()).toBe(false)
  })

  it('keeps what a person chose, whatever the type is', async () => {
    const form = await openForm(CREATE)
    await form.chooseType('holiday')
    await form.press()
    await form.chooseType('meeting')
    await form.chooseType('holiday')
    expect(form.isOn()).toBe(false)
  })

  it('never turns on by a later change of the type', async () => {
    const form = await openForm(EDIT)
    await form.chooseType('holiday')
    expect(form.isOn()).toBe(false)
  })

  it('leaves the mark alone when a person changed something else', async () => {
    calendars.getById.mockResolvedValue({ ...MEETING, isPublic: true })
    const form = await openForm(EDIT)
    await form.save()
    expect(calendars.update).toHaveBeenCalledTimes(1)
    expect(calendars.update.mock.calls[0]?.[1]).not.toHaveProperty('isPublic')
  })

  it('saves the mark that a person changed', async () => {
    const form = await openForm(EDIT)
    await form.press()
    await form.save()
    expect(calendars.update).toHaveBeenCalledWith(
      'cal-1',
      expect.objectContaining({ isPublic: true }),
    )
  })
})
