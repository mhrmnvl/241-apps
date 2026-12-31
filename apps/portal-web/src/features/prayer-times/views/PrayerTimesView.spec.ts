// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { landingApi } from '@/features/landing'
import { prayerCalendarApi } from '@/shared/api/prayerCalendarApi'
import { SAMPLE_CALENDAR, sampleMonth } from '@/test/prayerCalendar'
import PrayerTimesView from './PrayerTimesView.vue'

const calendarApi = vi.spyOn(prayerCalendarApi, 'get')
const monthApi = vi.spyOn(prayerCalendarApi, 'getMonth')

beforeEach(() => {
  vi.useFakeTimers()
  vi.setSystemTime('2026-12-30T01:00:00Z')
  calendarApi.mockReset().mockResolvedValue(SAMPLE_CALENDAR)
  monthApi
    .mockReset()
    .mockImplementation((month) => Promise.resolve(sampleMonth(month)))
  vi.spyOn(landingApi, 'getSchoolProfile').mockRejectedValue(new Error('down'))
})

afterEach(() => {
  vi.useRealTimers()
})

async function settle() {
  await flushPromises()
  await vi.advanceTimersByTimeAsync(0)
  await flushPromises()
}

async function openPage(address = '/prayer-times') {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/:page(.*)*', component: PrayerTimesView }],
  })
  await router.push(address)
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(PrayerTimesView, {
    global: { plugins: [router, [VueQueryPlugin, { queryClient }]] },
  })
  await settle()
  return { router, wrapper }
}

describe('prayer times of today', () => {
  it('shows both dates, the six times, the next one and the direction', async () => {
    const { wrapper } = await openPage()

    expect(wrapper.findAll('h1').map((title) => title.text())).toEqual([
      'Jadwal salat',
    ])
    const today = wrapper.get('#hari-ini')
    expect(today.text()).toContain('Rabu, 30 Desember 2026')
    expect(today.text()).toContain('21 Rajab 1448 H')
    expect(today.findAll('dd').map((time) => time.text())).toEqual([
      '04.10',
      '05.32',
      '11.52',
      '15.19',
      '18.08',
      '19.25',
    ])
    expect(today.get('.prayer-next').text()).toBe('Zuhur 3 jam 52 menit lagi')
    expect(today.get('.prayer-window--next').text()).toContain('Zuhur')
    expect(wrapper.get('#kiblat figcaption').text()).toBe(
      'Kiblat 295° dari utara',
    )
    expect(wrapper.text()).toContain('hisab Persis Times')
    wrapper.unmount()
  })

  it('counts to Fajr of tomorrow after Isha', async () => {
    vi.setSystemTime('2026-12-30T15:00:00Z')
    const { wrapper } = await openPage()

    expect(wrapper.get('.prayer-next').text()).toBe(
      'Subuh besok 6 jam 11 menit lagi',
    )
    expect(wrapper.get('.prayer-window--next').text()).toContain('04.11')
    wrapper.unmount()
  })

  it('loads again after midnight and again when the answer is of yesterday', async () => {
    vi.setSystemTime('2026-12-30T16:59:50Z')
    const { wrapper } = await openPage()
    expect(calendarApi).toHaveBeenCalledTimes(1)

    await vi.advanceTimersByTimeAsync(15_000)
    expect(calendarApi).toHaveBeenCalledTimes(2)
    expect(wrapper.get('#hari-ini').text()).toContain('Kamis, 31 Desember 2026')
    expect(wrapper.get('.prayer-next').text()).toBe('Subuh 4 jam 11 menit lagi')

    await vi.advanceTimersByTimeAsync(60_000)
    expect(calendarApi).toHaveBeenCalledTimes(3)
    wrapper.unmount()
    await vi.advanceTimersByTimeAsync(120_000)
    expect(calendarApi).toHaveBeenCalledTimes(3)
  })

  it('says that the times cannot be shown without a location', async () => {
    calendarApi.mockResolvedValue({ ...SAMPLE_CALENDAR, prayer: null })
    const { wrapper } = await openPage()

    expect(wrapper.get('#hari-ini').text()).toContain(
      'Waktu salat belum dapat ditampilkan',
    )
    expect(wrapper.find('#hari-ini dd').exists()).toBe(false)
    expect(wrapper.find('#kiblat').exists()).toBe(false)
    wrapper.unmount()
  })

  it('tells a failure, and a retry brings the times back', async () => {
    calendarApi.mockRejectedValue(new Error('down'))
    const { wrapper } = await openPage()
    expect(wrapper.find('#hari-ini dd').exists()).toBe(false)

    calendarApi.mockResolvedValue(SAMPLE_CALENDAR)
    await wrapper.get('#hari-ini [role="alert"] button').trigger('click')
    await settle()
    expect(wrapper.findAll('#hari-ini dd')).toHaveLength(6)
    wrapper.unmount()
  })
})

describe('prayer times of a month', () => {
  it('lists every day and marks today and Friday', async () => {
    const { wrapper } = await openPage()
    const month = wrapper.get('#sebulan')

    expect(monthApi).toHaveBeenCalledWith('2026-12')
    expect(month.get('h2').text()).toBe('Jadwal salat Desember 2026')
    expect(month.text()).toContain('Rajab 1448 H')
    expect(month.findAll('tbody tr')).toHaveLength(31)
    expect(month.get('[aria-current="date"]').text()).toContain('Rabu')
    expect(month.get('[aria-current="date"]').text()).toContain('21 Rajab')
    expect(
      month.findAll('.month-day--friday th').map((day) => day.text()),
    ).toEqual(['Jumat 4', 'Jumat 11', 'Jumat 18', 'Jumat 25'])
    expect(
      month
        .get('[aria-current="date"]')
        .findAll('.month-time')
        .map((time) => time.text()),
    ).toEqual(['04.10', '05.32', '11.52', '15.19', '18.08', '19.25'])
    wrapper.unmount()
  })

  it('goes to the months that the service offers and keeps them in the address', async () => {
    const { router, wrapper } = await openPage()
    const before = wrapper.get('[aria-label="Bulan sebelumnya"]')
    const after = wrapper.get('[aria-label="Bulan berikutnya"]')
    expect(before.attributes('disabled')).toBeDefined()

    await after.trigger('click')
    await settle()
    expect(router.currentRoute.value.query.month).toBe('2027-01')
    expect(wrapper.get('#sebulan h2').text()).toBe('Jadwal salat Januari 2027')
    expect(wrapper.find('#sebulan [aria-current="date"]').exists()).toBe(false)

    await before.trigger('click')
    await settle()
    expect(router.currentRoute.value.query.month).toBeUndefined()
    wrapper.unmount()

    const last = await openPage('/prayer-times?month=2027-11')
    expect(last.wrapper.get('#sebulan h2').text()).toBe(
      'Jadwal salat November 2027',
    )
    expect(
      last.wrapper
        .get('[aria-label="Bulan berikutnya"]')
        .attributes('disabled'),
    ).toBeDefined()
    last.wrapper.unmount()
  })

  it.each(['2026-11', '2027-12', '2027-13', 'besok'])(
    'shows this month for %s, which the service does not offer',
    async (month) => {
      const { wrapper } = await openPage(`/prayer-times?month=${month}`)
      expect(monthApi).toHaveBeenCalledWith('2026-12')
      expect(monthApi).toHaveBeenCalledTimes(1)
      wrapper.unmount()
    },
  )

  it('still shows today when the month fails, and a retry brings it', async () => {
    monthApi.mockRejectedValue(new Error('down'))
    const { wrapper } = await openPage()
    expect(wrapper.findAll('#hari-ini dd')).toHaveLength(6)
    expect(wrapper.find('table').exists()).toBe(false)
    expect(wrapper.text()).not.toContain('Cetak')

    monthApi.mockResolvedValue(sampleMonth('2026-12'))
    await wrapper.get('#sebulan [role="alert"] button').trigger('click')
    await settle()
    expect(wrapper.findAll('tbody tr')).toHaveLength(31)
    wrapper.unmount()
  })

  it('prints the month', async () => {
    const print = vi.fn()
    vi.stubGlobal('print', print)
    const { wrapper } = await openPage()
    const button = wrapper
      .findAll('button')
      .find((item) => item.text() === 'Cetak bulan ini')
    await button?.trigger('click')
    expect(print).toHaveBeenCalledOnce()
    vi.unstubAllGlobals()
    wrapper.unmount()
  })
})
