import type { components } from '@mts241alikhlash/academic-api'
import type { DeleteActionCallbacks } from '@/shared/table'

export type Curriculum = components['schemas']['CurriculumDto']
export type CurriculumDetail = components['schemas']['CurriculumDetailDto']
export type AcademicYearRef =
  components['schemas']['CurriculumAcademicYearRefDto']
export type CreateCurriculumPayload =
  components['schemas']['CreateCurriculumInput']
export type UpdateCurriculumPayload =
  components['schemas']['UpdateCurriculumInput']

export interface CurriculumColumnActions {
  showActions?: boolean
  canView?: boolean
  canUpdate?: boolean
  canDelete?: boolean
  onView?: (curriculum: Curriculum) => void
  onEdit?: (curriculum: Curriculum) => void
  onDelete?: (
    curriculum: Curriculum,
    callbacks: DeleteActionCallbacks,
  ) => Promise<void>
}
