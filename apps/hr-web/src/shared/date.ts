const JAKARTA_TZ = 'Asia/Jakarta'
const STALE_MINUTES = 15

export function todayJakartaDate(now: Date = new Date()): string {
  return new Intl.DateTimeFormat('en-CA', {
    timeZone: JAKARTA_TZ,
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
  }).format(now)
}

export function formatJakartaTime(iso: string | null | undefined): string {
  if (!iso) return '-'
  const date = new Date(iso)
  if (Number.isNaN(date.getTime())) return '-'
  const parts = new Intl.DateTimeFormat('en-GB', {
    timeZone: JAKARTA_TZ,
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
  }).formatToParts(date)
  const hour = parts.find((p) => p.type === 'hour')?.value ?? '00'
  const minute = parts.find((p) => p.type === 'minute')?.value ?? '00'
  return `${hour}:${minute}`
}

export function extractJakartaTime(iso: string | null | undefined): string {
  const formatted = formatJakartaTime(iso)
  return formatted === '-' ? '' : formatted
}

export function toJakartaIso(date: string, hhmm: string): string {
  return `${date}T${hhmm}:00+07:00`
}

export function formatIndonesianDate(iso: string | null | undefined): string {
  if (!iso) return '-'
  const date = new Date(iso)
  if (Number.isNaN(date.getTime())) return iso
  return date.toLocaleDateString('id-ID', {
    timeZone: JAKARTA_TZ,
    weekday: 'short',
    day: 'numeric',
    month: 'short',
  })
}

export function formatIndonesianDateTime(
  iso: string | null | undefined,
): string {
  if (!iso) return '-'
  const date = new Date(iso)
  if (Number.isNaN(date.getTime())) return iso
  return date.toLocaleString('id-ID', { timeZone: JAKARTA_TZ })
}

export function isDeviceStale(
  lastSeenAt: string | null | undefined,
  nowMs: number = Date.now(),
): boolean {
  if (!lastSeenAt) return true
  const seenMs = new Date(lastSeenAt).getTime()
  if (Number.isNaN(seenMs)) return true
  return nowMs - seenMs > STALE_MINUTES * 60_000
}

export function formatRelativeSeenAt(
  lastSeenAt: string | null | undefined,
  nowMs: number = Date.now(),
): string {
  if (!lastSeenAt) return 'Belum pernah connect'
  const seenMs = new Date(lastSeenAt).getTime()
  if (Number.isNaN(seenMs)) return 'Belum pernah connect'
  const diffMin = Math.floor((nowMs - seenMs) / 60_000)
  if (diffMin < 1) return 'Baru saja'
  if (diffMin < 60) return `${diffMin} menit lalu`
  const diffHours = Math.floor(diffMin / 60)
  if (diffHours < 24) return `${diffHours} jam lalu`
  return new Date(seenMs).toLocaleDateString('id-ID', { timeZone: JAKARTA_TZ })
}
