import {
  toDateInput,
  toTimeInput,
  toWibIso,
} from '@mts241alikhlash/web-shared/utils/format'

export function toLocalDateTimeInput(iso: string | null | undefined): string {
  const date = toDateInput(iso)
  return date && `${date}T${toTimeInput(iso)}`
}

export function toIsoFromLocalInput(local: string): string {
  const [date = '', time = ''] = local.trim().split('T')
  const iso = toWibIso(date, time)
  return iso && new Date(iso).toISOString()
}
