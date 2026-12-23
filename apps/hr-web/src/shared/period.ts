import { todayWib } from '@mts241alikhlash/web-shared/utils/format'

export function defaultPreviousPeriod(now: Date = new Date()): {
  year: number
  month: number
} {
  const [year = 0, month = 0] = todayWib(now).split('-').map(Number)
  return month === 1
    ? { year: year - 1, month: 12 }
    : { year, month: month - 1 }
}
