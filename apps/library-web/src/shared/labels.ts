import type { components } from '@mts241alikhlash/library-api'

type BadgeVariant =
  | 'default'
  | 'secondary'
  | 'destructive'
  | 'outline'
  | 'success'
  | 'warning'
  | 'info'

export const BORROWER_TYPE_LABELS: Record<
  components['schemas']['BorrowerType'],
  string
> = {
  STUDENT: 'Santri',
  EMPLOYEE: 'Pegawai',
}

export const COPY_CONDITION_LABELS: Record<
  components['schemas']['CopyCondition'],
  string
> = {
  GOOD: 'Baik',
  DAMAGED: 'Rusak',
  LOST: 'Hilang',
}

export const COPY_STATUS_LABELS: Record<
  components['schemas']['CopyStatus'],
  string
> = {
  AVAILABLE: 'Tersedia',
  BORROWED: 'Dipinjam',
  MAINTENANCE: 'Perbaikan',
  RETIRED: 'Dihapusbukukan',
}

export const COPY_STATUS_VARIANTS: Record<
  components['schemas']['CopyStatus'],
  BadgeVariant
> = {
  AVAILABLE: 'success',
  BORROWED: 'info',
  MAINTENANCE: 'warning',
  RETIRED: 'secondary',
}

export const ACQUISITION_SOURCE_LABELS: Record<
  components['schemas']['AcquisitionSource'],
  string
> = {
  BOS: 'Dana BOS',
  GRANT: 'Hibah / Wakaf',
  PURCHASE: 'Pembelian',
  OTHER: 'Lainnya',
}

export const LOAN_STATUS_LABELS: Record<
  components['schemas']['LoanStatus'],
  string
> = {
  ACTIVE: 'Aktif',
  RETURNED: 'Dikembalikan',
  LOST: 'Hilang',
}

export const LOAN_STATUS_VARIANTS: Record<
  components['schemas']['LoanStatus'],
  BadgeVariant
> = {
  ACTIVE: 'info',
  RETURNED: 'success',
  LOST: 'destructive',
}

export const RETURN_CONDITION_LABELS: Record<
  components['schemas']['ReturnCondition'],
  string
> = {
  GOOD: 'Baik',
  DAMAGED: 'Rusak',
}

export const FINE_REASON_LABELS: Record<
  components['schemas']['FineReason'],
  string
> = {
  OVERDUE: 'Keterlambatan',
  DAMAGED_BOOK: 'Kerusakan Buku',
  LOST_BOOK: 'Buku Hilang',
}

export const FINE_STATUS_LABELS: Record<
  components['schemas']['FineStatus'],
  string
> = {
  UNPAID: 'Belum Lunas',
  PAID: 'Lunas',
  WAIVED: 'Dibebaskan',
}

export const FINE_STATUS_VARIANTS: Record<
  components['schemas']['FineStatus'],
  BadgeVariant
> = {
  UNPAID: 'destructive',
  PAID: 'success',
  WAIVED: 'secondary',
}

export const CLEARANCE_STATUS_LABELS: Record<
  components['schemas']['ClearanceStatus'],
  string
> = {
  CLEAR: 'Bebas Pustaka',
  BLOCKED: 'Ada Tanggungan',
}

export const CLEARANCE_STATUS_VARIANTS: Record<
  components['schemas']['ClearanceStatus'],
  BadgeVariant
> = {
  CLEAR: 'success',
  BLOCKED: 'destructive',
}
