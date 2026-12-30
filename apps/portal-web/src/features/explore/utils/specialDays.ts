import { SPECIAL_DAYS } from '../data/specialDays'
import { shiftDay } from '@/shared/utils/dayMath'

export interface SpecialDay {
  name: string
  text: string
  date: string
  daysLeft: number
}

const LONGEST_WAIT = 385

export function upcomingDays(
  today: string,
  hijriDate: (day: string) => string | null,
): SpecialDay[] {
  const found = new Map<string, SpecialDay>()
  for (let daysLeft = 0; daysLeft <= LONGEST_WAIT; daysLeft += 1) {
    const date = shiftDay(today, daysLeft)
    const hijri = hijriDate(date)
    for (const { name, text, monthDay, hijriDay } of SPECIAL_DAYS) {
      const isToday = monthDay
        ? date.endsWith(`-${monthDay}`)
        : hijri?.startsWith(`${hijriDay} `)
      if (isToday && !found.has(name)) {
        found.set(name, { name, text, date, daysLeft })
      }
    }
    if (found.size === SPECIAL_DAYS.length) break
  }
  return [...found.values()]
}
