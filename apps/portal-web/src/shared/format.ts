const DATE_ONLY_PATTERN = /^(\d{4})-(\d{2})-(\d{2})$/
const TZ_SUFFIX_PATTERN = /(?:Z|[+-]\d{2}:\d{2})$/i

const DATE_ONLY_FORMATTER = new Intl.DateTimeFormat('id-ID', {
  dateStyle: 'long',
  timeZone: 'UTC',
})

const DATE_WIB_FORMATTER = new Intl.DateTimeFormat('id-ID', {
  dateStyle: 'long',
  timeZone: 'Asia/Jakarta',
})

const DATETIME_WIB_FORMATTER = new Intl.DateTimeFormat('id-ID', {
  dateStyle: 'long',
  timeStyle: 'short',
  timeZone: 'Asia/Jakarta',
})

const AGENDA_WIB_FORMATTER = new Intl.DateTimeFormat('id-ID', {
  dateStyle: 'full',
  timeStyle: 'short',
  timeZone: 'Asia/Jakarta',
})

const WIB_PARTS_FORMATTER = new Intl.DateTimeFormat('en-CA', {
  timeZone: 'Asia/Jakarta',
  year: 'numeric',
  month: '2-digit',
  day: '2-digit',
  hour: '2-digit',
  minute: '2-digit',
  hourCycle: 'h23',
})

function parseIsoDate(iso: string): Date | null {
  const parsed = new Date(iso)
  return Number.isNaN(parsed.getTime()) ? null : parsed
}

export function formatDateOnlyId(isoDate: string): string {
  const match = DATE_ONLY_PATTERN.exec(isoDate.trim())
  if (!match) return '-'
  const year = Number(match[1])
  const month = Number(match[2])
  const day = Number(match[3])
  const utcDate = new Date(Date.UTC(year, month - 1, day))
  if (
    utcDate.getUTCFullYear() !== year ||
    utcDate.getUTCMonth() !== month - 1 ||
    utcDate.getUTCDate() !== day
  ) {
    return '-'
  }
  return DATE_ONLY_FORMATTER.format(utcDate)
}

export function formatDateWib(iso: string): string {
  const parsed = parseIsoDate(iso)
  if (!parsed) return '-'
  return DATE_WIB_FORMATTER.format(parsed)
}

export function formatDateTimeWib(
  iso: string,
  options?: Intl.DateTimeFormatOptions,
): string {
  const parsed = parseIsoDate(iso)
  if (!parsed) return '-'
  if (!options) {
    return `${DATETIME_WIB_FORMATTER.format(parsed)} WIB`
  }
  const formatter = new Intl.DateTimeFormat('id-ID', {
    timeZone: 'Asia/Jakarta',
    ...options,
  })
  return `${formatter.format(parsed)} WIB`
}

export function formatAgendaRangeWib(startIso: string, endIso: string): string {
  const start = parseIsoDate(startIso)
  const end = parseIsoDate(endIso)
  if (!start || !end) return '-'
  return `${AGENDA_WIB_FORMATTER.format(start)} – ${AGENDA_WIB_FORMATTER.format(end)} WIB`
}

export function toLocalDateTimeInput(iso: string | null | undefined): string {
  if (!iso) return ''
  const parsed = parseIsoDate(iso)
  if (!parsed) return ''
  const parts = WIB_PARTS_FORMATTER.formatToParts(parsed)
  const get = (type: Intl.DateTimeFormatPartTypes) =>
    parts.find((part) => part.type === type)?.value ?? ''
  return `${get('year')}-${get('month')}-${get('day')}T${get('hour')}:${get('minute')}`
}

export function toIsoFromLocalInput(local: string): string {
  const trimmed = local.trim()
  if (!trimmed) return ''
  const normalized = TZ_SUFFIX_PATTERN.test(trimmed)
    ? trimmed
    : `${trimmed}+07:00`
  const parsed = parseIsoDate(normalized)
  return parsed ? parsed.toISOString() : ''
}
