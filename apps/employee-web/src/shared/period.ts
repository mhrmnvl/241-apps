import { MONTH_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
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

export const MONTH_OPTIONS = MONTH_NAMES.map((label, index) => ({
  value: String(index + 1),
  label,
}))

export function yearOptions(currentYear: number) {
  return Array.from({ length: 5 }, (_, index) => {
    const year = String(currentYear - 2 + index)
    return { value: year, label: year }
  })
}
