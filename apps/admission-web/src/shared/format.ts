import { formatAttachmentName } from '@mts241alikhlash/web-shared/utils/attachment-name'

const IDR_FORMATTER = new Intl.NumberFormat('id-ID', {
  style: 'currency',
  currency: 'IDR',
  maximumFractionDigits: 0,
})

const DATE_FORMATTER = new Intl.DateTimeFormat('id-ID', {
  day: 'numeric',
  month: 'long',
  year: 'numeric',
})

const JAKARTA_DATE_FORMATTER = new Intl.DateTimeFormat('id-ID', {
  day: 'numeric',
  month: 'long',
  year: 'numeric',
  timeZone: 'Asia/Jakarta',
})

const DATETIME_FORMATTER = new Intl.DateTimeFormat('id-ID', {
  day: 'numeric',
  month: 'short',
  year: 'numeric',
  hour: '2-digit',
  minute: '2-digit',
  timeZone: 'Asia/Jakarta',
})

const JAKARTA_ISO_FORMATTER = new Intl.DateTimeFormat('en-CA', {
  year: 'numeric',
  month: '2-digit',
  day: '2-digit',
  timeZone: 'Asia/Jakarta',
})

const MAX_UPLOAD_BYTES = 5 * 1024 * 1024
const IMAGE_MIME_TYPES = new Set(['image/jpeg', 'image/png', 'image/webp'])
const IMAGE_EXT_REGEX = /\.(?:jpe?g|png|webp)$/i

export interface DocumentSummaryCounts {
  approved: number
  rejected: number
  pending: number
  missing: number
  total: number
}

export function formatIDR(amount: number): string {
  return IDR_FORMATTER.format(amount)
}

export function formatDate(iso?: string | null): string {
  if (!iso) return '-'
  const date = new Date(iso)
  if (Number.isNaN(date.getTime())) return iso
  return DATE_FORMATTER.format(date)
}

export function formatJakartaDate(iso?: string | null): string {
  if (!iso) return '-'
  const date = new Date(iso)
  if (Number.isNaN(date.getTime())) return iso
  return JAKARTA_DATE_FORMATTER.format(date)
}

export function formatDateTime(iso?: string | null): string {
  if (!iso) return '-'
  const date = new Date(iso)
  if (Number.isNaN(date.getTime())) return iso
  return DATETIME_FORMATTER.format(date)
}

export function formatDateRange(
  start?: string | null,
  end?: string | null,
): string {
  if (!start && !end) return '-'
  return `${formatDate(start)} – ${formatDate(end)}`
}

export function jakartaToday(now: Date = new Date()): string {
  return JAKARTA_ISO_FORMATTER.format(now)
}

export function jakartaDaysUntil(
  targetIso: string,
  now: Date = new Date(),
): number {
  const targetDay = jakartaToday(new Date(targetIso))
  const currentDay = jakartaToday(now)
  const targetMs = Date.parse(`${targetDay}T00:00:00Z`)
  const currentMs = Date.parse(`${currentDay}T00:00:00Z`)
  return Math.round((targetMs - currentMs) / 86_400_000)
}

export function isWaveClosed(
  endDate?: string | null,
  now: Date = new Date(),
): boolean {
  if (!endDate) return false
  const dateOnly = endDate.slice(0, 10)
  return dateOnly < jakartaToday(now)
}

export function formatFileSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) {
    const kb = Math.round(bytes / 1024)
    return `${kb} KB`
  }
  const mb = (bytes / (1024 * 1024)).toLocaleString('id-ID', {
    maximumFractionDigits: 1,
  })
  return `${mb} MB`
}

export function normalizePhone(value: string): string {
  return value.replace(/[\s-]/g, '')
}

export function presentValue(value?: string | number | null): string {
  if (value === null || value === undefined) return 'Belum diisi'
  const text = String(value).trim()
  if (!text || text === '-') return 'Belum diisi'
  return text
}

export function documentSummaryText(counts: DocumentSummaryCounts): string {
  const parts: string[] = []
  if (counts.approved > 0) parts.push(`${counts.approved} disetujui`)
  if (counts.rejected > 0) parts.push(`${counts.rejected} ditolak`)
  if (counts.pending > 0) parts.push(`${counts.pending} menunggu`)
  if (counts.missing > 0) parts.push(`${counts.missing} belum diunggah`)
  if (parts.length === 0) return `0 dari ${counts.total} berkas`
  return `${parts.join(' · ')} dari ${counts.total} berkas`
}

export function standardDocumentFileName(
  docTypeName: string,
  fullName: string,
  originalName: string,
): string {
  const extMatch = /\.([a-z0-9]+)$/i.exec(originalName)
  const ext = extMatch?.[1]?.toLowerCase() ?? 'pdf'
  return formatAttachmentName(docTypeName, fullName, ext)
}

export function pdfFileError(file: File): string | null {
  if (file.size <= 0) return 'Berkas kosong.'
  const isPdf =
    file.type === 'application/pdf' || file.name.toLowerCase().endsWith('.pdf')
  if (!isPdf) return 'Berkas harus PDF.'
  if (file.size > MAX_UPLOAD_BYTES) return 'Ukuran berkas maksimal 5 MB.'
  return null
}

export function imageFileError(file: File): string | null {
  if (file.size <= 0) return 'Berkas kosong.'
  const isImage =
    IMAGE_MIME_TYPES.has(file.type) || IMAGE_EXT_REGEX.test(file.name)
  if (!isImage) return 'Gambar harus JPG, PNG, atau WebP.'
  if (file.size > MAX_UPLOAD_BYTES) return 'Ukuran gambar maksimal 5 MB.'
  return null
}
