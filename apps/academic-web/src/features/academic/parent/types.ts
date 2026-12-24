import { PARENT_RELATION_LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import type { components } from '@mts241alikhlash/student-api'

export type Parent = components['schemas']['ParentDto']
export type CreateParentPayload = components['schemas']['CreateParentInput']
export type UpdateParentPayload = components['schemas']['UpdateParentInput']
export type IncomeRange = components['schemas']['IncomeRange']
export type ParentRelation = components['schemas']['ParentRelation']

export interface ParentListParams {
  page?: number
  limit?: number
  search?: string
  occupationId?: string
}

export interface ParentColumnActions {
  onEdit?: (parent: Parent) => void
  onDelete?: (
    parent: Parent,
    callbacks: DeleteActionCallbacks,
  ) => void | Promise<void>
  canReadPersonal: boolean
  showActions?: boolean
  canUpdate?: boolean
  canDelete?: boolean
}

export const INCOME_RANGE_OPTIONS: { value: IncomeRange; label: string }[] = [
  { value: 'BELOW_500K', label: '< Rp 500.000' },
  { value: 'BETWEEN_500K_1M', label: 'Rp 500.000 - 1.000.000' },
  { value: 'BETWEEN_1M_2M', label: 'Rp 1.000.000 - 2.000.000' },
  { value: 'BETWEEN_2M_3M', label: 'Rp 2.000.000 - 3.000.000' },
  { value: 'ABOVE_3M', label: '> Rp 3.000.000' },
]

export const PARENT_RELATION_OPTIONS: {
  value: ParentRelation
  label: string
}[] = [
  { value: 'FATHER', label: PARENT_RELATION_LABELS.FATHER },
  { value: 'MOTHER', label: PARENT_RELATION_LABELS.MOTHER },
  { value: 'GUARDIAN', label: PARENT_RELATION_LABELS.GUARDIAN },
]

export function getIncomeRangeLabel(income?: IncomeRange | null): string {
  if (!income) return '-'
  return (
    INCOME_RANGE_OPTIONS.find((item) => item.value === income)?.label ?? income
  )
}

export function getParentRelationLabel(relation: ParentRelation): string {
  return PARENT_RELATION_LABELS[relation]
}
