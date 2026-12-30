import { describe, expect, it } from 'vitest'
import { SAMPLE_CALENDAR } from '@/test/prayerCalendar'
import {
  clockLabel,
  hijriDateOn,
  minutesOfDay,
  nextPrayer,
  prayerTimesOn,
} from './prayerCalendar'

describe('hijriDateOn', () => {
  it.each([
    ['2026-12-09', null],
    ['2026-12-10', '1 Rajab 1448 H'],
    ['2026-12-30', '21 Rajab 1448 H'],
    ['2027-01-08', '30 Rajab 1448 H'],
    ['2027-01-09', "1 Sya'ban 1448 H"],
    ['2027-03-10', '1 Syawal 1448 H'],
    ['2027-04-07', '29 Syawal 1448 H'],
    ['2027-04-08', null],
  ])('reads %s from the list of months', (day, expected) => {
    expect(hijriDateOn(day, SAMPLE_CALENDAR.hijriMonths)).toBe(expected)
  })

  it('knows no date without months', () => {
    expect(hijriDateOn('2026-12-30', [])).toBeNull()
  })
})

describe('prayerTimesOn', () => {
  it('gives the six times of the asked day', () => {
    const times = prayerTimesOn('2026-12-31', SAMPLE_CALENDAR)

    expect(
      times.map(({ name, minutes }) => `${name} ${clockLabel(minutes)}`),
    ).toEqual([
      'Subuh 04.11',
      'Terbit 05.32',
      'Zuhur 11.52',
      'Asar 15.19',
      'Magrib 18.08',
      'Isya 19.25',
    ])
  })

  it('gives nothing for another day, without a location or an answer', () => {
    expect(prayerTimesOn('2027-01-01', SAMPLE_CALENDAR)).toEqual([])
    expect(
      prayerTimesOn('2026-12-30', { ...SAMPLE_CALENDAR, prayer: null }),
    ).toEqual([])
    expect(prayerTimesOn('2026-12-30', undefined)).toEqual([])
  })
})

describe('nextPrayer', () => {
  it('points to the next prayer and skips the sunrise', () => {
    const times = prayerTimesOn('2026-12-30', SAMPLE_CALENDAR)

    expect(nextPrayer(times, minutesOfDay('05:00'))?.name).toBe('Zuhur')
    expect(nextPrayer(times, minutesOfDay('00:00'))?.name).toBe('Subuh')
    expect(nextPrayer(times, minutesOfDay('23:00'))).toBeNull()
  })
})
