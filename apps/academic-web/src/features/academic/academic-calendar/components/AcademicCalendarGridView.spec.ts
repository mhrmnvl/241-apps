// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { CalendarEventData } from '../types'
import AcademicCalendarGridView from './AcademicCalendarGridView.vue'

const EVENT: CalendarEventData = {
  id: 'cal-1',
  academicYearId: 'ay-1',
  semesterId: null,
  title: 'Pembagian Rapor',
  typeId: 'type-1',
  startDate: '2026-12-19',
  endDate: '2026-12-19',
  startTime: null,
  endTime: null,
  description: null,
  academicYear: { id: 'ay-1', name: '2026/2027', isActive: true },
  semester: null,
  type: { id: 'type-1', name: 'Evaluasi' },
  classrooms: [],
  isPublic: false,
}

function mountGrid() {
  return mount(AcademicCalendarGridView, {
    attachTo: document.body,
    props: { events: [EVENT], weeklyHolidays: [0] },
    global: {
      stubs: {
        CalendarToolbar: {
          props: ['currentMonth', 'currentYear'],
          emits: ['prev', 'next', 'today', 'month-change', 'year-change'],
          template:
            '<div><span data-test="month">{{ currentMonth }}</span><span data-test="year">{{ currentYear }}</span><button data-test="next" @click="$emit(\'next\')" /></div>',
        },
      },
    },
  })
}

describe('AcademicCalendarGridView', () => {
  beforeEach(() => {
    vi.useFakeTimers({ toFake: ['Date'] })
    vi.setSystemTime(new Date(2026, 11, 10))
  })

  afterEach(() => {
    vi.useRealTimers()
    document.body.innerHTML = ''
  })

  it('renders the month grid with the event and marks the weekly holiday', async () => {
    const wrapper = mountGrid()
    await flushPromises()

    expect(wrapper.find('.ec-month-view').exists()).toBe(true)
    expect(wrapper.text()).toContain('Pembagian Rapor')
    expect(wrapper.findAll('.ec-col-head.ec-holiday')).toHaveLength(1)
    expect(wrapper.find('.ec-col-head.ec-sun').classes()).toContain(
      'ec-holiday',
    )
    expect(wrapper.find('.ec-col-head.ec-mon').classes()).not.toContain(
      'ec-holiday',
    )
    wrapper.unmount()
  })

  it('moves to the next month and reports it to the toolbar', async () => {
    const wrapper = mountGrid()
    await flushPromises()
    expect(wrapper.get('[data-test="month"]').text()).toBe('11')

    await wrapper.get('[data-test="next"]').trigger('click')
    await flushPromises()

    expect(wrapper.get('[data-test="month"]').text()).toBe('0')
    expect(wrapper.get('[data-test="year"]').text()).toBe('2027')
    wrapper.unmount()
  })

  it('emits the clicked event', async () => {
    const wrapper = mountGrid()
    await flushPromises()

    await wrapper.get('.ec-event').trigger('click')

    expect(wrapper.emitted('event-click')?.[0]).toEqual([EVENT])
    wrapper.unmount()
  })
})
