import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import type { components } from '@mts241alikhlash/student-api'
import type { ParentRelation } from '@/features/academic/parent'

export type StudentParent = components['schemas']['StudentParentDto']
export type CreateStudentParentPayload =
  components['schemas']['CreateStudentParentInput']
export type UpdateStudentParentPayload =
  components['schemas']['UpdateStudentParentInput']

export interface StudentParentListParams {
  page?: number
  limit?: number
  search?: string
  relation?: ParentRelation
  isPrimary?: boolean
}

export interface StudentParentColumnActions {
  canReadPersonal: boolean
  onEdit: (item: StudentParent) => void
  onDelete: (
    item: StudentParent,
    callbacks: DeleteActionCallbacks,
  ) => void | Promise<void>
  canUpdate: boolean
  canDelete: boolean
}
