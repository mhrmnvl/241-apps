import type { components } from '@mts241alikhlash/academic-api'
import type { DeleteActionCallbacks } from '@/shared/table'

export type Grade = components['schemas']['GradeDto']
export type CreateGradePayload = components['schemas']['CreateGradeInput']
export type UpdateGradePayload = components['schemas']['UpdateGradeInput']
export type GradeAcademicYear = components['schemas']['GradeAcademicYearDto']
export type AssignCurriculumPayload =
  components['schemas']['AssignCurriculumInput']

export interface GradeColumnActions {
  showActions?: boolean
  canUpdate?: boolean
  canDelete?: boolean
  onEdit?: (item: Grade) => void
  onDelete?: (item: Grade, callbacks: DeleteActionCallbacks) => Promise<void>
}
