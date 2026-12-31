import { describe, expect, it } from 'vitest'
import { SAMPLE_CALENDAR } from '@/test/prayerCalendar'
import {
  clockLabel,
  durationLabel,
  hijriDateOn,
  hijriMonthsLabel,
  minutesOfDay,
  nextPrayer,
  prayerTimesOn,
  upcomingPrayer,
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

describe('hijriMonthsLabel', () => {
  it.each([
    [['2026-12-31', '2027-01-01'], 'Rajab 1448 H'],
    [['2027-01-08', '2027-01-09'], "Rajab dan Sya'ban 1448 H"],
    [
      ['2027-01-08', '2027-01-09', '2027-02-08'],
      "Rajab, Sya'ban, dan Ramadhan 1448 H",
    ],
    [['2026-12-01'], ''],
  ])('names the months of %s', (days, expected) => {
    expect(hijriMonthsLabel(days, SAMPLE_CALENDAR.hijriMonths)).toBe(expected)
  })

  it('names both years when a new one begins', () => {
    const months = [
      { startDate: '2027-05-08', month: 12, year: 1448 },
      { startDate: '2027-06-06', month: 1, year: 1449 },
    ]
    expect(hijriMonthsLabel(['2027-06-01', '2027-06-30'], months)).toBe(
      'Dzulhijjah 1448 H dan Muharram 1449 H',
    )
  })
})

describe('upcomingPrayer', () => {
  const today = prayerTimesOn('2026-12-30', SAMPLE_CALENDAR)
  const tomorrow = prayerTimesOn('2026-12-31', SAMPLE_CALENDAR)

  it.each([
    ['08:00', 'Zuhur', '3 jam 52 menit', false],
    ['11:51', 'Zuhur', '1 menit', false],
    ['11:52', 'Asar', '3 jam 27 menit', false],
    ['17:08', 'Magrib', '1 jam', false],
    ['19:25', 'Subuh', '8 jam 46 menit', true],
    ['23:59', 'Subuh', '4 jam 12 menit', true],
  ])('at %s waits for %s', (clock, name, left, isTomorrow) => {
    const next = upcomingPrayer(today, tomorrow, minutesOfDay(clock))
    expect(next).toMatchObject({ name, isTomorrow })
    expect(durationLabel(next?.left ?? 0)).toBe(left)
  })

  it('knows none without times', () => {
    expect(upcomingPrayer([], tomorrow, 0)).toBeNull()
    expect(upcomingPrayer(today, [], minutesOfDay('23:00'))).toBeNull()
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
