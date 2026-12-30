import { shiftDay } from '@/shared/utils/dayMath'

const SUNDAY = 0

export function visitDays(today: string, count: number): string[] {
  return Array.from({ length: count + Math.ceil(count / 6) }, (_, index) =>
    shiftDay(today, index + 1),
  )
    .filter((day) => new Date(`${day}T00:00:00Z`).getUTCDay() !== SUNDAY)
    .slice(0, count)
}
