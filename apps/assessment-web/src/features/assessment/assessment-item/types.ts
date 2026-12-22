import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import type { components } from '@mts241alikhlash/assessment-api'

export type AssessmentType = components['schemas']['AssessmentType']
export type AssessmentItem = components['schemas']['AssessmentItemDto']
export type CreateAssessmentItemRequest =
  components['schemas']['CreateAssessmentItemRequest']
export type UpdateAssessmentItemRequest =
  components['schemas']['UpdateAssessmentItemRequest']
export type ExamImportRow = components['schemas']['ExamImportRowDto']
export type ExamImportPreview =
  components['schemas']['ExamItemImportPreviewDto']
export type ExamImportResult = components['schemas']['ExamItemImportResultDto']

export const ASSESSMENT_TYPES: readonly AssessmentType[] = [
  'DAILY',
  'ASSIGNMENT',
  'PRACTICAL',
  'MIDTERM',
  'FINAL',
]

export interface AssessmentItemColumnActions {
  canUpdate?: boolean
  canDelete?: boolean
  hideType?: boolean
  typeFirst?: boolean
  nameLabel?: string
  showDate?: boolean
  showStatus?: boolean
  subjectName?: (item: AssessmentItem) => string
  gradeName?: (item: AssessmentItem) => string
  classroomName?: (item: AssessmentItem) => string
  onEdit?: (item: AssessmentItem) => void
  onGrade?: (item: AssessmentItem) => void
  onDelete?: (
    item: AssessmentItem,
    callbacks: DeleteActionCallbacks,
  ) => void | Promise<void>
}
