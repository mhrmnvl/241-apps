import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import type { components } from '@mts241alikhlash/academic-api'

export type TeachingAssignment = components['schemas']['TeachingAssignmentDto']
export type CreateTeachingAssignmentPayload =
  components['schemas']['CreateTeachingAssignmentInput']
export type CreateTeachingAssignmentsResult =
  components['schemas']['CreateTeachingAssignmentsResultDto']
export type UpdateTeachingAssignmentPayload =
  components['schemas']['UpdateTeachingAssignmentInput']

export interface TeachingAssignmentSubjectOption {
  id: string
  name: string
  code?: string | null
}

export interface TeachingAssignmentQueryParams {
  search?: string
  page?: number
  limit?: number
  classroomId?: string
  subjectId?: string
  semesterId?: string
  employeeId?: string
}

export interface TeachingAssignmentColumnActions {
  semesterLabels?: Record<string, string>
  showActions?: boolean
  canUpdate?: boolean
  canDelete?: boolean
  onEdit?: (item: TeachingAssignment) => void
  onDelete?: (
    item: TeachingAssignment,
    callbacks: DeleteActionCallbacks,
  ) => Promise<void>
}
