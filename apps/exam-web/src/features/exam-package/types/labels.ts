import type { BadgeVariant } from '@mts241alikhlash/ui/badge'
import type {
  ExamPackageStatus,
  ItemResolution,
  QuestionMarker,
} from './package'

export const PACKAGE_STATUS_LABELS: Record<ExamPackageStatus, string> = {
  DRAFT: 'Draf',
  SUBMITTED: 'Menunggu tinjauan',
  RETURNED: 'Dikembalikan',
  APPROVED: 'Disetujui',
  LOCKED: 'Terjadwal',
}

const STATUS_VARIANTS: Record<ExamPackageStatus, BadgeVariant> = {
  DRAFT: 'secondary',
  SUBMITTED: 'warning',
  RETURNED: 'destructive',
  APPROVED: 'success',
  LOCKED: 'info',
}

const MARKER_LABELS: Record<QuestionMarker, string> = {
  NEW: 'Baru',
  CHANGED: 'Diubah',
  COPIED: 'Salinan',
}

const RESOLUTION_LABELS: Record<ItemResolution, string> = {
  NORMAL: 'Penilaian normal',
  BONUS_ALL: 'Bonus untuk semua',
  KEY_OVERRIDE: 'Ganti kunci jawaban',
}

export const resolutionLabel = (resolution: ItemResolution): string =>
  RESOLUTION_LABELS[resolution]

export const statusVariant = (status: ExamPackageStatus): BadgeVariant =>
  STATUS_VARIANTS[status]

export const markerVariant = (marker: QuestionMarker): BadgeVariant =>
  marker === 'COPIED' ? 'outline' : 'default'

export const packageStatusLabel = (status: ExamPackageStatus): string =>
  PACKAGE_STATUS_LABELS[status]

export const markerLabel = (marker: QuestionMarker): string =>
  MARKER_LABELS[marker]
