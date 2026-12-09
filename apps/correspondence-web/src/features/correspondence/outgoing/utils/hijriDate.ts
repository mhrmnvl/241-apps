export const HIJRI_MONTHS = [
  'Muharram',
  'Safar',
  'Rabiul Awal',
  'Rabiul Akhir',
  'Jumadil Awal',
  'Jumadil Akhir',
  'Rajab',
  "Sya'ban",
  'Ramadhan',
  'Syawal',
  "Dzulqa'dah",
  'Dzulhijjah',
] as const

const hijriFormatter = new Intl.DateTimeFormat(
  'en-u-ca-islamic-umalqura-nu-latn',
  {
    timeZone: 'UTC',
    day: 'numeric',
    month: 'numeric',
    year: 'numeric',
  },
)

const gregorianFormatter = new Intl.DateTimeFormat('id-ID', {
  timeZone: 'UTC',
  day: 'numeric',
  month: 'long',
  year: 'numeric',
})

const jakartaDateFormatter = new Intl.DateTimeFormat('en-CA', {
  timeZone: 'Asia/Jakarta',
  year: 'numeric',
  month: '2-digit',
  day: '2-digit',
})

function parseDateInput(input: Date | string): Date {
  if (input instanceof Date) {
    return new Date(input.getTime())
  }
  const trimmed = input.trim()
  if (!trimmed) {
    return new Date(Number.NaN)
  }
  const dateOnlyMatch = /^(\d{4})-(\d{2})-(\d{2})$/.exec(trimmed)
  if (dateOnlyMatch) {
    const year = Number(dateOnlyMatch[1])
    const month = Number(dateOnlyMatch[2])
    const day = Number(dateOnlyMatch[3])
    const parsed = new Date(Date.UTC(year, month - 1, day))
    if (
      parsed.getUTCFullYear() !== year ||
      parsed.getUTCMonth() + 1 !== month ||
      parsed.getUTCDate() !== day
    ) {
      return new Date(Number.NaN)
    }
    return parsed
  }
  return new Date(trimmed)
}

export function formatHijriDate(input: Date | string): string {
  const date = parseDateInput(input)
  if (Number.isNaN(date.getTime())) {
    throw new RangeError('Invalid date')
  }
  const parts = hijriFormatter.formatToParts(date)
  const partValue = (type: string) =>
    Number(parts.find((item) => item.type === type)?.value)
  const day = partValue('day')
  const month = partValue('month')
  const year = partValue('year')
  const monthName = HIJRI_MONTHS[month - 1]
  if (!monthName || !Number.isFinite(day) || !Number.isFinite(year)) {
    throw new RangeError('Unable to format Hijri date')
  }
  return `${day} ${monthName} ${year} H`
}

export function tryFormatHijriDate(
  input: Date | string | null | undefined,
): string {
  if (!input) return ''
  try {
    return formatHijriDate(input)
  } catch {
    return ''
  }
}

export function formatGregorianDate(
  input: Date | string | null | undefined,
): string {
  if (!input) return ''
  const date = parseDateInput(input)
  if (Number.isNaN(date.getTime())) return ''
  return gregorianFormatter.format(date)
}

export function todayIsoDate(): string {
  return jakartaDateFormatter.format(new Date())
}

export function toDateOnly(iso: string | null | undefined): string {
  if (!iso) return ''
  const trimmed = iso.trim()
  if (/^\d{4}-\d{2}-\d{2}/.test(trimmed)) {
    return trimmed.slice(0, 10)
  }
  return ''
}

export function toDateInputValue(isoString: string | null | undefined): string {
  return toDateOnly(isoString) || todayIsoDate()
}
