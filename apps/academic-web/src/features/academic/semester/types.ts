import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import type { components as AcademicComponents } from '@mts241alikhlash/academic-api'
import type { components as StudentComponents } from '@mts241alikhlash/student-api'

export type Semester = AcademicComponents['schemas']['SemesterDto']
export type CreateSemesterPayload =
  AcademicComponents['schemas']['CreateSemesterInput']
export type UpdateSemesterPayload =
  AcademicComponents['schemas']['UpdateSemesterInput']
export type RolloverSemesterPayload =
  AcademicComponents['schemas']['RolloverSemesterInput']
export type RolloverSummary =
  AcademicComponents['schemas']['RolloverSummaryDto']
export type PromotionClassroom = AcademicComponents['schemas']['ClassroomDto']
export type CopyClassroomsPayload =
  AcademicComponents['schemas']['CopyClassroomsInput']
export type CopyClassroomsResult =
  AcademicComponents['schemas']['CopyClassroomsResultDto']

export type PromotionAction = StudentComponents['schemas']['PromotionAction']
export type GenerateRecommendationPayload =
  StudentComponents['schemas']['GenerateRecommendationInput']
export type PromotionRecommendationResponse =
  StudentComponents['schemas']['PromotionRecommendationDto']
export type PromotionRecommendationItem =
  StudentComponents['schemas']['PromotionRecommendationItemDto']
export type PromotionPayload = StudentComponents['schemas']['PromotionInput']
export type PromotionStudentPayload =
  StudentComponents['schemas']['PromotionStudentInput']
export type PromotionPreviewResponse =
  StudentComponents['schemas']['PromotionPreviewDto']
export type PromotionResult = StudentComponents['schemas']['PromotionResultDto']

export interface AcademicYearRef {
  id: string
  name: string
  startYear?: number
  isActive?: boolean
}

export interface RolloverSummaryRow {
  label: string
  created: number
  skipped: number
}

export interface PromotionStudentDecision {
  studentId: string
  sourceClassroomId: string
  targetClassroomId?: string
  action: PromotionAction
  approved: boolean
  declineReason?: string
}

export interface PromotionPreviewRow {
  studentId: string
  studentName: string
  nis: string
  sourceClass: string
  targetClass: string
  approved: boolean
  declineReason?: string
}

export interface SemesterColumnActions {
  showActions: boolean
  canUpdate: boolean
  canDelete: boolean
  onEdit: (semester: Semester) => void
  onDelete: (
    semester: Semester,
    callbacks: DeleteActionCallbacks,
  ) => Promise<void>
  onActivate: (semester: Semester) => void
  onDeactivate: (semester: Semester) => void
}
