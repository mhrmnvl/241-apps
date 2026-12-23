import {
  toDateInput,
  toTimeInput,
  toWibIso,
} from '@mts241alikhlash/web-shared/utils/format'

export function toInstant(date: string, time: string): string {
  return new Date(toWibIso(date, time)).toISOString()
}

export function fromInstant(iso: string): { date: string; time: string } {
  return { date: toDateInput(iso), time: toTimeInput(iso) }
}
