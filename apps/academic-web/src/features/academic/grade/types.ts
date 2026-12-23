import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import type { components } from '@mts241alikhlash/academic-api'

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
