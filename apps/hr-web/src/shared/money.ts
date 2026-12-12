export const MONTH_NAMES = [
  'Januari',
  'Februari',
  'Maret',
  'April',
  'Mei',
  'Juni',
  'Juli',
  'Agustus',
  'September',
  'Oktober',
  'November',
  'Desember',
] as const

const RUPIAH_FORMATTER = new Intl.NumberFormat('id-ID', {
  style: 'currency',
  currency: 'IDR',
  minimumFractionDigits: 0,
  maximumFractionDigits: 0,
})

const COUNT_FORMATTER = new Intl.NumberFormat('id-ID')

export function formatRupiah(value: number | null | undefined): string {
  if (value === null || value === undefined || Number.isNaN(value)) {
    return '-'
  }
  return RUPIAH_FORMATTER.format(value)
}

export function formatCount(value: number | null | undefined): string {
  if (value === null || value === undefined || Number.isNaN(value)) {
    return '-'
  }
  return COUNT_FORMATTER.format(value)
}

export function formatPeriod(year: number, month: number): string {
  const name = MONTH_NAMES[month - 1] ?? String(month)
  return `${name} ${year}`
}

export function defaultPreviousPeriod(now: Date = new Date()): {
  year: number
  month: number
} {
  const monthIndex = now.getMonth()
  if (monthIndex === 0) {
    return { year: now.getFullYear() - 1, month: 12 }
  }
  return { year: now.getFullYear(), month: monthIndex }
}
