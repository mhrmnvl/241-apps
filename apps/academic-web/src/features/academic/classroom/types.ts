import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import type { components as AcademicComponents } from '@mts241alikhlash/academic-api'
import type { components as StudentComponents } from '@mts241alikhlash/student-api'

export type Classroom = AcademicComponents['schemas']['ClassroomDto']
export type CreateClassroomPayload =
  AcademicComponents['schemas']['CreateClassroomInput']
export type UpdateClassroomPayload =
  AcademicComponents['schemas']['UpdateClassroomInput']
export type CopyClassroomsPayload =
  AcademicComponents['schemas']['CopyClassroomsInput']
export type CopyClassroomsResult =
  AcademicComponents['schemas']['CopyClassroomsResultDto']

export type ClassroomSupervisor =
  AcademicComponents['schemas']['ClassroomContextSupervisorDto']
export type CreateClassroomSupervisorPayload =
  AcademicComponents['schemas']['CreateClassroomSupervisorInput']
export type UpdateClassroomSupervisorPayload =
  AcademicComponents['schemas']['UpdateClassroomSupervisorInput']

export type ClassroomStructure =
  AcademicComponents['schemas']['ClassroomContextStructureDto']
export type CreateClassroomStructurePayload =
  AcademicComponents['schemas']['CreateClassroomStructureInput']
export type UpdateClassroomStructurePayload =
  AcademicComponents['schemas']['UpdateClassroomStructureInput']

export type ClassroomEnrollment = StudentComponents['schemas']['EnrollmentDto']
export type EnrollmentStatus = StudentComponents['schemas']['EnrollmentStatus']
export type BulkCreateEnrollmentPayload =
  StudentComponents['schemas']['BulkCreateEnrollmentInput']
export type BulkCreateEnrollmentResult =
  StudentComponents['schemas']['BulkCreateResultDto']
export type TransferEnrollmentPayload =
  StudentComponents['schemas']['TransferEnrollmentInput']
export type BulkTransferEnrollmentPayload =
  StudentComponents['schemas']['BulkTransferEnrollmentInput']
export type BulkTransferEnrollmentResult =
  StudentComponents['schemas']['BulkTransferResultDto']
export type DropEnrollmentPayload =
  StudentComponents['schemas']['DropEnrollmentInput']
export type MyClassroom = StudentComponents['schemas']['MyClassroomDto']

export interface StructureFormValues {
  supervisorId: string
  presidentId: string
  vicePresidentId: string
  secretaryId: string
  treasurerId: string
}

export interface ClassroomColumnActions {
  activeSemesterId?: string
  showActions?: boolean
  canDelete?: boolean
  onManage?: (classroom: Classroom) => void
  onDelete?: (
    classroom: Classroom,
    callbacks: DeleteActionCallbacks,
  ) => Promise<void>
}
