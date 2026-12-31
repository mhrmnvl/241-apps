import { HIJRI_MONTH_NAMES, MONTH_NAMES } from '../constants/labels'

export type DateValue = string | Date | null | undefined

interface ParsedDate {
  date: Date
  plain: boolean
}

const EMPTY = '-'
const DATE_PREFIX = /^(\d{4})-(\d{2})-(\d{2})(?=$|T)/
const OFFSET_SUFFIX = /(?:Z|[+-]\d{2}:?\d{2})$/i
const CLOCK = /^([01]\d|2[0-3]):([0-5]\d)(?::[0-5]\d(?:\.\d+)?)?$/

const inBothZones = (locale: string, options: Intl.DateTimeFormatOptions) => ({
  plain: new Intl.DateTimeFormat(locale, { ...options, timeZone: 'UTC' }),
  wib: new Intl.DateTimeFormat(locale, {
    ...options,
    timeZone: 'Asia/Jakarta',
  }),
})

const DATE_FORMATTERS = {
  short: inBothZones('id-ID', {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
  }),
  long: inBothZones('id-ID', { dateStyle: 'long' }),
  weekday: inBothZones('id-ID', {
    weekday: 'short',
    day: 'numeric',
    month: 'short',
    year: 'numeric',
  }),
  weekdayLong: inBothZones('id-ID', { dateStyle: 'full' }),
  numeric: inBothZones('id-ID', {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
  }),
}

type DateStyle = keyof typeof DATE_FORMATTERS

const WEEKDAY_FORMATTERS = inBothZones('id-ID', { weekday: 'long' })

const HIJRI_FORMATTERS = inBothZones('en-u-ca-islamic-umalqura-nu-latn', {
  day: 'numeric',
  month: 'numeric',
  year: 'numeric',
})

const INPUT_FORMATTERS = inBothZones('sv-SE', {
  year: 'numeric',
  month: '2-digit',
  day: '2-digit',
  hour: '2-digit',
  minute: '2-digit',
  second: '2-digit',
  hourCycle: 'h23',
})

const RUPIAH_FORMATTER = new Intl.NumberFormat('id-ID', {
  style: 'currency',
  currency: 'IDR',
  minimumFractionDigits: 0,
  maximumFractionDigits: 0,
})

const NUMBER_FORMATTERS = new Map<number, Intl.NumberFormat>()

const BYTE_UNITS = ['B', 'KB', 'MB', 'GB', 'TB'] as const

function isCalendarDate(year: number, month: number, day: number): boolean {
  const probe = new Date(Date.UTC(year, month - 1, day))
  return probe.getUTCMonth() === month - 1 && probe.getUTCDate() === day
}

function parseDate(value: DateValue): ParsedDate | null {
  if (!value) return null
  if (value instanceof Date) {
    return Number.isNaN(value.getTime()) ? null : { date: value, plain: false }
  }
  const text = value.trim()
  const match = DATE_PREFIX.exec(text)
  if (!match) return null
  if (!isCalendarDate(Number(match[1]), Number(match[2]), Number(match[3]))) {
    return null
  }
  const plain = text.length === 10
  const date = new Date(
    plain || OFFSET_SUFFIX.test(text) ? text : `${text}+07:00`,
  )
  return Number.isNaN(date.getTime()) ? null : { date, plain }
}

function formatWith(
  formatters: ReturnType<typeof inBothZones>,
  { date, plain }: ParsedDate,
): string {
  return (plain ? formatters.plain : formatters.wib).format(date)
}

export function formatDate(
  value: DateValue,
  style: DateStyle = 'short',
): string {
  const parsed = parseDate(value)
  return parsed ? formatWith(DATE_FORMATTERS[style], parsed) : EMPTY
}

export function formatWeekday(value: DateValue): string {
  const parsed = parseDate(value)
  return parsed ? formatWith(WEEKDAY_FORMATTERS, parsed) : EMPTY
}

export function formatTime(value: DateValue): string {
  return toTimeInput(value).replace(':', '.') || EMPTY
}

export function formatDateTime(
  value: DateValue,
  options: {
    style?: 'short' | 'long'
    zone?: boolean
    seconds?: boolean
  } = {},
): string {
  const date = formatDate(value, options.style)
  const parsed = parseDate(value)
  if (!parsed || parsed.plain) return date
  const time = formatWith(INPUT_FORMATTERS, parsed)
    .slice(11, options.seconds ? 19 : 16)
    .replaceAll(':', '.')
  return `${date}, ${time}${options.zone ? ' WIB' : ''}`
}

export function formatAction(
  verb: string,
  name?: string | null,
  at?: DateValue,
): string {
  const moment = at ? formatDateTime(at) : ''
  if (name) return `${verb} oleh ${name}${moment && `, ${moment}`}`
  return moment && `${verb} ${moment}`
}

export function formatDateRange(
  start: DateValue,
  end: DateValue,
  style?: DateStyle,
): string {
  const dates = [formatDate(start, style), formatDate(end, style)].filter(
    (text) => text !== EMPTY,
  )
  return [...new Set(dates)].join(' – ') || EMPTY
}

export function formatDateTimeRange(
  start: DateValue,
  end: DateValue,
  style: DateStyle = 'weekday',
): string {
  const [from, to] = [formatDate(start, style), formatDate(end, style)]
  if (from === EMPTY || to === EMPTY) return EMPTY
  const endDay = from === to ? '' : `${to}, `
  return `${from}, ${formatTime(start)} – ${endDay}${formatTime(end)} WIB`
}

export function formatMonthYear(year: number, month: number): string {
  const name = MONTH_NAMES[month - 1]
  return name ? `${name} ${year}` : EMPTY
}

export function formatHijriDate(value: DateValue): string {
  const parsed = parseDate(value)
  if (!parsed) return EMPTY
  const [month, day, year] = formatWith(HIJRI_FORMATTERS, parsed).split(/\D+/)
  return `${day} ${HIJRI_MONTH_NAMES[Number(month) - 1]} ${year} H`
}

export function todayWib(now: Date = new Date()): string {
  return toDateInput(now)
}

export function currentYearWib(now?: Date): number {
  return Number(todayWib(now).slice(0, 4))
}

export function currentMonthWib(now?: Date): number {
  return Number(todayWib(now).slice(5, 7))
}

export function toDateInput(value: DateValue): string {
  const parsed = parseDate(value)
  return parsed ? formatWith(INPUT_FORMATTERS, parsed).slice(0, 10) : ''
}

export function toTimeInput(value: DateValue): string {
  const clock = typeof value === 'string' ? CLOCK.exec(value.trim()) : null
  if (clock) return `${clock[1]}:${clock[2]}`
  const parsed = parseDate(value)
  return parsed && !parsed.plain
    ? formatWith(INPUT_FORMATTERS, parsed).slice(11, 16)
    : ''
}

export function toWibIso(date: string, time: string): string {
  const day = toDateInput(date)
  const clock = toTimeInput(time)
  return day && clock ? `${day}T${clock}:00+07:00` : ''
}

export function formatRupiah(value: number | null | undefined): string {
  if (value === null || value === undefined || Number.isNaN(value)) return EMPTY
  return RUPIAH_FORMATTER.format(value)
}

export function formatNumber(
  value: number | null | undefined,
  maxDecimals = 2,
): string {
  if (value === null || value === undefined || !Number.isFinite(value)) {
    return EMPTY
  }
  let formatter = NUMBER_FORMATTERS.get(maxDecimals)
  if (!formatter) {
    formatter = new Intl.NumberFormat('id-ID', {
      maximumFractionDigits: maxDecimals,
    })
    NUMBER_FORMATTERS.set(maxDecimals, formatter)
  }
  return formatter.format(value)
}

export function formatList(items: string[]): string {
  return new Intl.ListFormat('id').format(items)
}

const CHOICES_FORMATTER = new Intl.ListFormat('id', { type: 'disjunction' })

export function formatChoices(items: string[]): string {
  return CHOICES_FORMATTER.format(items)
}

export function formatBytes(value: number | null | undefined): string {
  if (value === null || value === undefined || !(value >= 0)) return EMPTY
  let scaled = value
  let unit = 0
  while (Math.round(scaled * 10) / 10 >= 1024 && unit < BYTE_UNITS.length - 1) {
    scaled /= 1024
    unit += 1
  }
  return `${formatNumber(scaled, 1)} ${BYTE_UNITS[unit]}`
}
