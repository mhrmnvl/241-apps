import type { components } from '@mts241alikhlash/portal-api'
import { HIJRI_MONTH_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import { formatList } from '@mts241alikhlash/web-shared/utils/format'
import { daysUntil } from './dayMath'

export type PrayerCalendar = components['schemas']['PrayerCalendarDto']
export type PrayerMonth = components['schemas']['PrayerMonthDto']
export type PrayerDay = components['schemas']['PrayerDayDto']
export type HijriMonth = components['schemas']['HijriMonthDto']

export interface PrayerTime {
  name: string
  minutes: number
}

export interface UpcomingPrayer extends PrayerTime {
  left: number
  isTomorrow: boolean
}

const SHORTEST_MONTH = 29
const DAY_MINUTES = 1440

export function hijriDateOn(day: string, months: HijriMonth[]): string | null {
  const next = months.findIndex(({ startDate }) => startDate > day)
  const month = next === -1 ? months.at(-1) : months[next - 1]
  if (!month) return null
  const date = daysUntil(day, month.startDate) + 1
  if (next === -1 && date > SHORTEST_MONTH) return null
  return `${date} ${HIJRI_MONTH_NAMES[month.month - 1]} ${month.year} H`
}

export function hijriMonthsLabel(days: string[], months: HijriMonth[]): string {
  const named = [
    ...new Set(
      days.flatMap(
        (day) => hijriDateOn(day, months)?.replace(/^\d+ /, '') ?? [],
      ),
    ),
  ]
  const names = named.map((name, index) => {
    const year = name.slice(-7)
    return named[index + 1]?.endsWith(year) ? name.slice(0, -7) : name
  })
  return formatList(names)
}

export function prayerTimesOn(
  day: string,
  calendar: PrayerCalendar | undefined,
): PrayerTime[] {
  const times = calendar?.prayer?.days.find(({ date }) => date === day)
  return times ? prayerTimesOf(times) : []
}

export function prayerTimesOf(times: PrayerDay): PrayerTime[] {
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

export function upcomingPrayer(
  today: PrayerTime[],
  tomorrow: PrayerTime[],
  now: number,
): UpcomingPrayer | null {
  const next = nextPrayer(today, now)
  if (next) return { ...next, left: next.minutes - now, isTomorrow: false }
  const first = tomorrow[0]
  if (!today.length || !first) return null
  return { ...first, left: first.minutes + DAY_MINUTES - now, isTomorrow: true }
}

export function durationLabel(minutes: number): string {
  const hours = Math.floor(minutes / 60)
  return [
    hours > 0 ? `${hours} jam` : '',
    minutes % 60 > 0 || hours === 0 ? `${minutes % 60} menit` : '',
  ]
    .filter(Boolean)
    .join(' ')
}
