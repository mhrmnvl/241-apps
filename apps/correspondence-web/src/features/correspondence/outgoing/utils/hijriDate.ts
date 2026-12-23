import {
  formatHijriDate,
  toDateInput,
  todayWib,
  type DateValue,
} from '@mts241alikhlash/web-shared/utils/format'

export function letterHijriDate(value: DateValue): string {
  return toDateInput(value) ? formatHijriDate(value) : ''
}

export function dateInputOrToday(value: DateValue): string {
  return toDateInput(value) || todayWib()
}
