import { shiftDay } from '@/shared/utils/dayMath'

const WEEK = 7

export function visitDays(
  today: string,
  weekdays: number[],
  count: number,
): string[] {
  const offered = new Set(weekdays.map((weekday) => weekday % WEEK))
  if (offered.size === 0) return []
  const weeks = Math.ceil(count / offered.size) + 1
  return Array.from({ length: weeks * WEEK }, (_, index) =>
    shiftDay(today, index + 1),
  )
    .filter((day) => offered.has(new Date(`${day}T00:00:00Z`).getUTCDay()))
    .slice(0, count)
}
