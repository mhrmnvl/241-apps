import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount, RouterLinkStub } from '@vue/test-utils'
import type { Component } from 'vue'
import type { PrayerCalendar, PrayerMonth } from '@/shared/utils/prayerCalendar'
import { shiftDay } from '@/shared/utils/dayMath'

const TIMES = {
  fajr: '04:10',
  sunrise: '05:32',
  dhuhr: '11:52',
  asr: '15:19',
  maghrib: '18:08',
  isha: '19:25',
}

export const SAMPLE_CALENDAR: PrayerCalendar = {
  hijriMonths: [
    { startDate: '2026-12-10', month: 7, year: 1448 },
    { startDate: '2027-01-09', month: 8, year: 1448 },
    { startDate: '2027-02-08', month: 9, year: 1448 },
    { startDate: '2027-03-10', month: 10, year: 1448 },
  ],
  prayer: {
    qiblaBearing: 295.1762,
    days: [
      { date: '2026-12-30', ...TIMES },
      { date: '2026-12-31', ...TIMES, fajr: '04:11' },
    ],
  },
}

export function sampleMonth(month: string): PrayerMonth {
  const [year = 0, number = 1] = month.split('-').map(Number)
  const length = new Date(Date.UTC(year, number, 0)).getUTCDate()
  return {
    month,
    days: Array.from({ length }, (_, index) => ({
      date: shiftDay(`${month}-01`, index),
      ...TIMES,
    })),
  }
}

export function mountWithQueries(component: Component, props = {}) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(component, {
    props,
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs: { RouterLink: RouterLinkStub },
    },
  })
}

export async function mountLoaded(component: Component, props = {}) {
  const wrapper = mountWithQueries(component, props)
  await flushPromises()
  return wrapper
}
