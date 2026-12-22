import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import type { components as AcademicComponents } from '@mts241alikhlash/academic-api'
import type { components as StudentComponents } from '@mts241alikhlash/student-api'

export type Subject = AcademicComponents['schemas']['SubjectDto']
export type SubjectRecord = AcademicComponents['schemas']['SubjectRecordDto']
export type CreateSubjectPayload =
  AcademicComponents['schemas']['CreateSubjectInput']
export type UpdateSubjectPayload =
  AcademicComponents['schemas']['UpdateSubjectInput']
export type MyClassroom = StudentComponents['schemas']['MyClassroomDto']
export type MySubjectAssignment =
  StudentComponents['schemas']['ContextTeachingAssignment']

export interface SubjectColumnActions {
  showActions?: boolean
  canUpdate?: boolean
  canDelete?: boolean
  onEdit?: (subject: Subject) => void
  onDelete?: (
    subject: Subject,
    callbacks: DeleteActionCallbacks,
  ) => Promise<void>
}
