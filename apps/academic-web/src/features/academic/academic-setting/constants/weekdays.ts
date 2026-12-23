import { WEEKDAY_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
export const WEEKDAYS = WEEKDAY_NAMES.map((label, value) => ({
  value,
  short: label.slice(0, 3),
  label,
}))

export const DEFAULT_WEEKLY_HOLIDAY = 0

export function isWeeklyHoliday(
  date: Date,
  weeklyHolidays: readonly number[],
): boolean {
  return weeklyHolidays.includes(date.getDay())
}

export function formatWeeklyHolidays(
  weeklyHolidays: readonly number[],
): string {
  const named = WEEKDAYS.filter((day) =>
    weeklyHolidays.includes(day.value),
  ).map((day) => day.label)

  return named.length > 0 ? named.join(', ') : 'Tidak ada'
}
