const PLAIN_TIME_RE = /^(\d{2}:\d{2})(?::\d{2})?$/
const ISO_TIME_RE = /T(\d{2}:\d{2})/
const ISO_DATE_RE = /^(\d{4})-(\d{2})-(\d{2})/

const DATE_FORMATTERS = {
  short: new Intl.DateTimeFormat('id-ID', {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
    timeZone: 'UTC',
  }),
  long: new Intl.DateTimeFormat('id-ID', {
    day: 'numeric',
    month: 'long',
    year: 'numeric',
    timeZone: 'UTC',
  }),
  weekday: new Intl.DateTimeFormat('id-ID', {
    weekday: 'long',
    day: 'numeric',
    month: 'long',
    year: 'numeric',
    timeZone: 'UTC',
  }),
} as const

export function extractHHMM(value?: string | null): string {
  if (!value) return ''
  const trimmed = value.trim()
  if (!trimmed) return ''
  const plainMatch = PLAIN_TIME_RE.exec(trimmed)
  if (plainMatch?.[1]) return plainMatch[1]
  const isoMatch = ISO_TIME_RE.exec(trimmed)
  if (isoMatch?.[1]) return isoMatch[1]
  return ''
}

export function formatIndonesianDate(
  dateStr?: string | null,
  style: 'short' | 'long' | 'weekday' = 'long',
): string {
  if (!dateStr) return '-'
  const match = ISO_DATE_RE.exec(dateStr.trim())
  if (!match) return '-'
  const year = Number(match[1])
  const month = Number(match[2])
  const day = Number(match[3])
  const date = new Date(Date.UTC(year, month - 1, day))
  if (
    date.getUTCFullYear() !== year ||
    date.getUTCMonth() !== month - 1 ||
    date.getUTCDate() !== day
  ) {
    return '-'
  }
  return DATE_FORMATTERS[style].format(date)
}
