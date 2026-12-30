// @vitest-environment happy-dom
import { flushPromises } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import PrayerClock from '@/features/explore/components/PrayerClock.vue'
import LandingCalendarSection from '@/features/landing/components/LandingCalendarSection.vue'
import LandingMorningSection from '@/features/landing/components/LandingMorningSection.vue'
import LandingTodayStrip from '@/features/landing/components/LandingTodayStrip.vue'
import { agendaApi } from '@/features/agenda/api/agendaApi'
import {
  mountLoaded,
  mountWithQueries,
  SAMPLE_CALENDAR,
} from '@/test/prayerCalendar'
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

describe('today strip', () => {
  it('shows the Hijri date and the next prayer, and tomorrow after Isha', async () => {
    const wrapper = await mountLoaded(LandingTodayStrip)
    expect(wrapper.get('.today-hijri').text()).toBe('21 Rajab 1448 H')
    expect(wrapper.get('.today-prayer').text()).toBe('Zuhur pukul 11.52')

    vi.setSystemTime('2026-12-30T15:00:00Z')
    await vi.advanceTimersByTimeAsync(15_000)
    expect(wrapper.get('.today-prayer').text()).toBe('Subuh pukul 04.11')
    wrapper.unmount()
  })

  it('keeps its lines while loading and shows no time or Hijri date', async () => {
    calendarApi.mockReturnValue(new Promise(() => undefined))
    const wrapper = mountWithQueries(LandingTodayStrip)
    await flushPromises()

    expect(wrapper.text()).toContain('Rabu, 30 Desember 2026')
    expect(wrapper.get('.today-hijri').text()).toBe('')
    expect(wrapper.get('.today-prayer').text()).toBe('')
    wrapper.unmount()
  })

  it('loads again after midnight and again when the answer is of yesterday', async () => {
    vi.setSystemTime('2026-12-30T16:59:50Z')
    const wrapper = await mountLoaded(LandingTodayStrip)
    expect(calendarApi).toHaveBeenCalledTimes(1)

    await vi.advanceTimersByTimeAsync(15_000)
    expect(calendarApi).toHaveBeenCalledTimes(2)
    expect(wrapper.text()).toContain('Kamis, 31 Desember 2026')
    expect(wrapper.get('.today-hijri').text()).toBe('22 Rajab 1448 H')
    expect(wrapper.get('.today-prayer').text()).toBe('Subuh pukul 04.11')

    await vi.advanceTimersByTimeAsync(60_000)
    expect(calendarApi).toHaveBeenCalledTimes(3)
    wrapper.unmount()
    await vi.advanceTimersByTimeAsync(120_000)
    expect(calendarApi).toHaveBeenCalledTimes(3)
  })
})

describe('prayer clock', () => {
  it('shows the six times, the direction and the source', async () => {
    const wrapper = await mountLoaded(PrayerClock)

    expect(wrapper.findAll('dd').map((time) => time.text())).toEqual([
      '04.10',
      '05.32',
      '11.52',
      '15.19',
      '18.08',
      '19.25',
    ])
    expect(wrapper.get('.prayer-next').text()).toBe('Zuhur 3 jam 52 menit lagi')
    expect(wrapper.get('figcaption').text()).toBe('Kiblat 295° dari utara')
    expect(wrapper.text()).toContain('hisab Persis Times')
    wrapper.unmount()
  })

  it('says that the times cannot be shown without a location', async () => {
    calendarApi.mockResolvedValue({ ...SAMPLE_CALENDAR, prayer: null })
    const wrapper = await mountLoaded(PrayerClock)

    expect(wrapper.text()).toContain('Waktu salat belum dapat ditampilkan')
    expect(wrapper.find('dd').exists()).toBe(false)
    expect(wrapper.find('figure').exists()).toBe(false)
    wrapper.unmount()
  })
})

describe('after a failure', () => {
  beforeEach(() => {
    calendarApi.mockRejectedValue(new Error('down'))
  })

  it('shows neither a time nor a Hijri date in the strip and the calendar', async () => {
    const strip = await mountLoaded(LandingTodayStrip)
    expect(strip.text()).not.toMatch(/pukul|\d H$/)
    const calendar = await mountLoaded(LandingCalendarSection)
    expect(calendar.get('.calendar-date').text()).toContain('30 Desember 2026')
    expect(calendar.get('.calendar-hijri-date').text()).toBe('')
    expect(
      calendar
        .findAll('.calendar-hijri')
        .map((day) => day.text())
        .join(''),
    ).toBe('')
    strip.unmount()
    calendar.unmount()
  })

  it('tells it in the clock, and a retry brings the times back', async () => {
    const wrapper = await mountLoaded(PrayerClock)
    expect(wrapper.get('[role="alert"]').text()).toContain(
      'Waktu salat belum dapat ditampilkan',
    )
    expect(wrapper.find('dd').exists()).toBe(false)

    calendarApi.mockResolvedValue(SAMPLE_CALENDAR)
    await wrapper.get('[role="alert"] button').trigger('click')
    await flushPromises()
    await vi.advanceTimersByTimeAsync(0)
    expect(wrapper.findAll('dd')).toHaveLength(6)
    wrapper.unmount()
  })
})

describe('other sections', () => {
  it('shows both dates in the calendar', async () => {
    const wrapper = await mountLoaded(LandingCalendarSection)

    expect(wrapper.get('.calendar-hijri-date').text()).toBe('21 Rajab 1448 H')
    expect(wrapper.get('[aria-current="date"]').attributes('aria-label')).toBe(
      'Rabu, 30 Desember 2026, 21 Rajab 1448 H',
    )
    wrapper.unmount()
  })

  it('counts Fajr of tomorrow in the morning plan', async () => {
    const wrapper = await mountLoaded(LandingMorningSection)
    expect(wrapper.text()).toContain('Bangun, Subuh')
    expect(wrapper.get('.morning-step--wake strong').text()).toBe('04.11')
    wrapper.unmount()

    calendarApi.mockResolvedValue({ ...SAMPLE_CALENDAR, prayer: null })
    const without = await mountLoaded(LandingMorningSection)
    expect(without.text()).toContain('Waktu Subuh belum ikut dihitung')
    without.unmount()
  })
})
