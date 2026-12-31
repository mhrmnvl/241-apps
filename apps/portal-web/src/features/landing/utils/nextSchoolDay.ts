import { formatWeekday } from '@mts241alikhlash/web-shared/utils/format'
import { shiftDay } from '@/shared/utils/dayMath'
import { SCHOOL_DAYS } from '../data/schoolDays'
import type { ClassTimetable } from '../types'

export function nextSchoolDay(classroom: ClassTimetable, today: string) {
  for (let step = 1; step <= 7; step += 1) {
    const date = shiftDay(today, step)
    const dayName = formatWeekday(date)
    const found = classroom.days.find(({ day }) => SCHOOL_DAYS[day] === dayName)
    const startTime = found?.slots[0]?.startTime
    if (startTime) return { date, dayName, startTime }
  }
  return null
}
