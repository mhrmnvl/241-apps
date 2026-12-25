import type { components } from '@mts241alikhlash/student-api'
import type { IncomeRange, ParentRelation } from '@/features/academic/parent'

export type Student = components['schemas']['StudentDto']
export type UpdateStudentPayload = components['schemas']['UpdateStudentInput']
export type CreateStudentWithRelationsPayload =
  components['schemas']['CreateStudentWithRelationsInput']
export type ParentWithRelationInput =
  components['schemas']['ParentWithRelationInput']
export type BulkImportStudentRow =
  components['schemas']['BulkImportStudentRowDto']
export type BulkImportRowResult =
  components['schemas']['BulkImportRowResultDto']
export type BulkImportResult =
  components['schemas']['BulkImportStudentsResponseDto']
export type ResolveBulkImportConflict =
  components['schemas']['ResolveBulkImportConflictDto']
export type ResolveBulkImportError =
  components['schemas']['ResolveBulkImportErrorDto']
export type ResolveBulkImportResult =
  components['schemas']['ResolveBulkImportResponseDto']
export type StudentSortBy = components['schemas']['StudentSortKey']
export type FamilyStatus = components['schemas']['FamilyStatus']
export type UserGender = components['schemas']['UserGender']

export interface StudentListParams {
  page?: number
  limit?: number
  search?: string
  classroomId?: string
  gradeId?: string
  sortBy?: StudentSortBy
  sortOrder?: 'asc' | 'desc'
}

export interface StudentExportParams {
  search?: string
  classroomId?: string
  gradeId?: string
  isActive?: boolean
}

export interface StudentWizardParent {
  relation: ParentRelation
  name: string
  nik: string
  birthPlace: string
  birthDate: string
  email: string
  phone: string
  occupationId: string
  income: IncomeRange | ''
  isPrimary: boolean
}

export interface StudentColumnActions {
  onViewDetail?: (student: Student) => void
  onEdit?: (student: Student) => void
  onDelete?: (
    student: Student,
    callbacks: { closeAlert: () => void; setLoading: (s: boolean) => void },
  ) => Promise<void>
  onToggleActive?: (student: Student, isActive: boolean) => Promise<void>
  canReadProfiles?: boolean
  canUpdate?: boolean
  canDelete?: boolean
}
