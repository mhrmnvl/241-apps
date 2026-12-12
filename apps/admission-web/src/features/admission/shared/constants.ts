import type { BadgeVariants } from '@mts241alikhlash/ui/badge'
import type {
  AdmissionDocumentRequirement,
  AdmissionDocumentStatus,
  AdmissionPaymentStatus,
  AdmissionStatus,
  AdmissionType,
} from './types'

type BadgeVariant = NonNullable<BadgeVariants['variant']>

export const STATUS_LABELS: Record<AdmissionStatus, string> = {
  DRAFT: 'Draf',
  SUBMITTED: 'Menunggu Verifikasi',
  REVISION_NEEDED: 'Perlu Perbaikan',
  VERIFIED: 'Terverifikasi',
  ACCEPTED: 'Diterima',
  ENROLLING: 'Proses Daftar Ulang',
  REJECTED: 'Ditolak',
  ENROLLED: 'Terdaftar',
}

export const STATUS_BADGE_VARIANTS: Record<AdmissionStatus, BadgeVariant> = {
  DRAFT: 'secondary',
  SUBMITTED: 'info',
  REVISION_NEEDED: 'warning',
  VERIFIED: 'success',
  ACCEPTED: 'success',
  ENROLLING: 'info',
  REJECTED: 'destructive',
  ENROLLED: 'default',
}

export const DOCUMENT_STATUS_LABELS: Record<AdmissionDocumentStatus, string> = {
  PENDING: 'Menunggu',
  APPROVED: 'Disetujui',
  REJECTED: 'Ditolak',
}

export const DOCUMENT_STATUS_VARIANTS: Record<
  AdmissionDocumentStatus,
  BadgeVariant
> = {
  PENDING: 'warning',
  APPROVED: 'success',
  REJECTED: 'destructive',
}

export const DOCUMENT_REQUIREMENT_LABELS: Record<
  AdmissionDocumentRequirement,
  string
> = {
  REQUIRED: 'Wajib saat pendaftaran',
  LATER: 'Susulan',
  OPTIONAL: 'Opsional',
}

export const PAYMENT_STATUS_LABELS: Record<AdmissionPaymentStatus, string> = {
  UNPAID: 'Belum Bayar',
  PENDING: 'Menunggu Verifikasi',
  VERIFIED: 'Terverifikasi',
  REJECTED: 'Ditolak',
}

export const PAYMENT_STATUS_VARIANTS: Record<
  AdmissionPaymentStatus,
  BadgeVariant
> = {
  UNPAID: 'secondary',
  PENDING: 'warning',
  VERIFIED: 'success',
  REJECTED: 'destructive',
}

export const ADMISSION_TYPE_LABELS: Record<AdmissionType, string> = {
  NEW: 'Santri Baru',
  TRANSFER: 'Pindahan',
}

export const RELATION_LABELS: Record<string, string> = {
  FATHER: 'Ayah',
  MOTHER: 'Ibu',
  GUARDIAN: 'Wali',
}

export const GENDER_LABELS: Record<string, string> = {
  MALE: 'Laki-laki',
  FEMALE: 'Perempuan',
}

export const LIFE_STATUS = {
  alive: 'Masih hidup',
  dead: 'Meninggal',
  unknown: 'Tidak diketahui',
} as const
