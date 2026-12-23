import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import type { components } from '@mts241alikhlash/academic-api'

export type CurriculumSubject = components['schemas']['CurriculumSubjectDto']
export type CreateCurriculumSubjectPayload =
  components['schemas']['CreateCurriculumSubjectInput']
export type UpdateCurriculumSubjectPayload =
  components['schemas']['UpdateCurriculumSubjectInput']
export type BulkCreateCurriculumSubjectsResult =
  components['schemas']['BulkCreateCurriculumSubjectsResultDto']
export type SubjectOption = components['schemas']['SubjectDto']

export interface CurriculumSubjectColumnActions {
  showActions?: boolean
  canUpdate?: boolean
  canDelete?: boolean
  onEdit?: (item: CurriculumSubject) => void
  onDelete?: (
    item: CurriculumSubject,
    callbacks: DeleteActionCallbacks,
  ) => Promise<void>
}
