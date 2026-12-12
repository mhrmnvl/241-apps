const DATETIME_FORMATTER = new Intl.DateTimeFormat('id-ID', {
  day: '2-digit',
  month: 'short',
  year: 'numeric',
  hour: '2-digit',
  minute: '2-digit',
  timeZone: 'Asia/Jakarta',
})

export function formatDateTimeWib(iso: string | null | undefined): string {
  if (!iso) return '-'
  const parsed = new Date(iso)
  if (Number.isNaN(parsed.getTime())) return '-'
  return `${DATETIME_FORMATTER.format(parsed)} WIB`
}

export function formatBytes(bytes: number, decimals = 2): string {
  if (bytes <= 0) return '0 B'
  const base = 1024
  const precision = decimals < 0 ? 0 : decimals
  const units = ['B', 'KB', 'MB', 'GB', 'TB']
  const exponent = Math.min(
    Math.floor(Math.log(bytes) / Math.log(base)),
    units.length - 1,
  )
  const scaled = Number.parseFloat(
    (bytes / Math.pow(base, exponent)).toFixed(precision),
  )
  return `${scaled} ${units[exponent]}`
}
