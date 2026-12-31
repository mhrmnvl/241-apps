// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import LandingCalendarSection from '@/features/landing/components/LandingCalendarSection.vue'
import LandingMorningSection from '@/features/landing/components/LandingMorningSection.vue'
import { agendaApi } from '@/features/agenda/api/agendaApi'
import { SAMPLE_TIMETABLE } from '@/test/academicParts'
import { mountLoaded, SAMPLE_CALENDAR } from '@/test/prayerCalendar'
import { prayerCalendarApi } from '../api/prayerCalendarApi'

const calendarApi = vi.spyOn(prayerCalendarApi, 'get')

beforeEach(() => {
  vi.useFakeTimers()
  vi.setSystemTime('2026-12-30T01:00:00Z')
  calendarApi.mockReset().mockResolvedValue(SAMPLE_CALENDAR)
  vi.spyOn(agendaApi, 'listPublic').mockResolvedValue({
    data: [],
    meta: { page: 1, limit: 20, total: 0 },
  })
})

afterEach(() => {
  vi.useRealTimers()
})

describe('after a failure', () => {
  beforeEach(() => {
    calendarApi.mockRejectedValue(new Error('down'))
  })

  it('shows neither a time nor a Hijri date in the calendar', async () => {
    const calendar = await mountLoaded(LandingCalendarSection, { entries: [] })
    expect(calendar.get('.calendar-date').text()).toContain('30 Desember 2026')
    expect(calendar.get('.calendar-hijri-date').text()).toBe('')
    expect(
      calendar
        .findAll('.calendar-hijri')
        .map((day) => day.text())
        .join(''),
    ).toBe('')
    calendar.unmount()
  })
})

describe('other sections', () => {
  it('shows both dates in the calendar', async () => {
    const wrapper = await mountLoaded(LandingCalendarSection, { entries: [] })

    expect(wrapper.get('.calendar-hijri-date').text()).toBe('21 Rajab 1448 H')
    expect(wrapper.get('[aria-current="date"]').attributes('aria-label')).toBe(
      'Rabu, 30 Desember 2026, 21 Rajab 1448 H',
    )
    wrapper.unmount()
  })

  it('counts Fajr of tomorrow in the morning plan', async () => {
    const wrapper = await mountLoaded(LandingMorningSection, {
      classroom: SAMPLE_TIMETABLE[0],
    })
    expect(wrapper.text()).toContain('Bangun, Subuh')
    expect(wrapper.get('.morning-step--wake strong').text()).toBe('04.11')
    wrapper.unmount()

    calendarApi.mockResolvedValue({ ...SAMPLE_CALENDAR, prayer: null })
    const without = await mountLoaded(LandingMorningSection, {
      classroom: SAMPLE_TIMETABLE[0],
    })
    expect(without.text()).toContain('Waktu Subuh belum ikut dihitung')
    without.unmount()
  })
})
