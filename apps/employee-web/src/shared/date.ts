import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
const STALE_MINUTES = 15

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
  return formatDate(lastSeenAt)
}
