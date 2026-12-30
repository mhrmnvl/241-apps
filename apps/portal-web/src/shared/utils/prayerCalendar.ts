import type { components } from '@mts241alikhlash/portal-api'
import { HIJRI_MONTH_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import { daysUntil } from './dayMath'

export type PrayerCalendar = components['schemas']['PrayerCalendarDto']
export type HijriMonth = components['schemas']['HijriMonthDto']

export interface PrayerTime {
  name: string
  minutes: number
}

const SHORTEST_MONTH = 29

export function hijriDateOn(day: string, months: HijriMonth[]): string | null {
  const next = months.findIndex(({ startDate }) => startDate > day)
  const month = next === -1 ? months.at(-1) : months[next - 1]
  if (!month) return null
  const date = daysUntil(day, month.startDate) + 1
  if (next === -1 && date > SHORTEST_MONTH) return null
  return `${date} ${HIJRI_MONTH_NAMES[month.month - 1]} ${month.year} H`
}

export function prayerTimesOn(
  day: string,
  calendar: PrayerCalendar | undefined,
): PrayerTime[] {
  const times = calendar?.prayer?.days.find(({ date }) => date === day)
  if (!times) return []
  return [
    { name: 'Subuh', minutes: minutesOfDay(times.fajr) },
    { name: 'Terbit', minutes: minutesOfDay(times.sunrise) },
    { name: 'Zuhur', minutes: minutesOfDay(times.dhuhr) },
    { name: 'Asar', minutes: minutesOfDay(times.asr) },
    { name: 'Magrib', minutes: minutesOfDay(times.maghrib) },
    { name: 'Isya', minutes: minutesOfDay(times.isha) },
  ]
}

export function minutesOfDay(clock: string): number {
  const [hours = 0, minutes = 0] = clock.split(':').map(Number)
  return hours * 60 + minutes
}

export function clockLabel(minutes: number): string {
  const hours = String(Math.floor(minutes / 60)).padStart(2, '0')
  return `${hours}.${String(minutes % 60).padStart(2, '0')}`
}

export function nextPrayer(
  times: PrayerTime[],
  now: number,
): PrayerTime | null {
  return (
    times.find(({ name, minutes }) => name !== 'Terbit' && minutes > now) ??
    null
  )
}
