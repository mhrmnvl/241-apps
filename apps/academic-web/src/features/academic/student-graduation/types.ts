import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import type { components as LibraryComponents } from '@mts241alikhlash/library-api'
import type { components } from '@mts241alikhlash/student-api'

export type StudentGraduation = components['schemas']['StudentGraduationDto']
export type CreateStudentGraduationPayload =
  components['schemas']['CreateStudentGraduationInput']
export type UpdateStudentGraduationPayload =
  components['schemas']['UpdateStudentGraduationInput']
export type BulkGraduatePayload = components['schemas']['BulkGraduateInput']
export type BulkGraduationResult =
  components['schemas']['BulkGraduationResultDto']
export type GraduationCandidate =
  components['schemas']['GraduationCandidateDto']
export type GraduationCandidateList =
  components['schemas']['GraduationCandidateListDto']
export type GraduationHold = components['schemas']['GraduationHoldDto']
export type LibraryClearance =
  LibraryComponents['schemas']['ClassroomClearanceReport']

export interface StudentGraduationListParams {
  page?: number
  limit?: number
  academicYearId?: string
  search?: string
}

export interface GraduationStudentDecision {
  studentId: string
  approved: boolean
  declineReason?: string
}

export interface GraduationPreviewRow {
  studentId: string
  nis: string
  studentName: string
  classroomName: string
  approved: boolean
  declineReason?: string
}

export interface StudentGraduationColumnActions {
  resolveNis: (studentId: string, username?: string) => string
  resolveNisn: (studentId: string) => string
  canUpdate: boolean
  canDelete: boolean
  onEdit: (item: StudentGraduation) => void
  onDelete: (
    item: StudentGraduation,
    callbacks: DeleteActionCallbacks,
  ) => Promise<void>
}
