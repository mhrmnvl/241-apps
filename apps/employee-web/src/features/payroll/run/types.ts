import type { BadgeVariant } from '@mts241alikhlash/ui/badge'
import type { components } from '@mts241alikhlash/employee-api'

export type PayrollRun = components['schemas']['PayrollRunDto']
export type PayrollRunKind = components['schemas']['PayrollRunKind']
export type PayrollRunStatus = components['schemas']['PayrollRunStatus']
export type CreatePayrollRunInput =
  components['schemas']['CreatePayrollRunInput']
export type RecalculatedPayrollRun =
  components['schemas']['RecalculatedPayrollRunDto']
export type PreviousDraftComparison =
  components['schemas']['PreviousDraftComparison']
export type PayslipSummary = components['schemas']['PayslipSummaryDto']

export const RUN_KIND_LABEL: Record<PayrollRunKind, string> = {
  ORIGINAL: 'Utama',
  ADJUSTMENT: 'Penyesuaian',
}

export const RUN_STATUS_VARIANTS: Record<PayrollRunStatus, BadgeVariant> = {
  DRAFT: 'secondary',
  SUBMITTED: 'warning',
  APPROVED: 'success',
}

export const RUN_STATUS_LABEL: Record<PayrollRunStatus, string> = {
  DRAFT: 'Draf',
  SUBMITTED: 'Diajukan',
  APPROVED: 'Disetujui',
}
