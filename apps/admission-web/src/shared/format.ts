import { toDateInput, todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { formatAttachmentName } from '@mts241alikhlash/web-shared/utils/attachment-name'

export const MAX_DOCUMENT_BYTES = 10 * 1024 * 1024
const MAX_IMAGE_BYTES = 5 * 1024 * 1024
const IMAGE_MIME_TYPES = new Set(['image/jpeg', 'image/png', 'image/webp'])
const IMAGE_EXT_REGEX = /\.(?:jpe?g|png|webp)$/i

export interface DocumentSummaryCounts {
  approved: number
  rejected: number
  pending: number
  missing: number
  total: number
}

export function jakartaDaysUntil(
  targetIso: string,
  now: Date = new Date(),
): number {
  const targetDay = toDateInput(targetIso)
  const currentDay = todayWib(now)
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
  return dateOnly < todayWib(now)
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
  if (file.size > MAX_DOCUMENT_BYTES) return 'Ukuran berkas maksimal 10 MB.'
  return null
}

export function imageFileError(file: File): string | null {
  if (file.size <= 0) return 'Berkas kosong.'
  const isImage =
    IMAGE_MIME_TYPES.has(file.type) || IMAGE_EXT_REGEX.test(file.name)
  if (!isImage) return 'Gambar harus JPG, PNG, atau WebP.'
  if (file.size > MAX_IMAGE_BYTES) return 'Ukuran gambar maksimal 5 MB.'
  return null
}
