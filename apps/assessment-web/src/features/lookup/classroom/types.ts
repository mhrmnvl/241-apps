import type { components as AcademicSchemas } from '@mts241alikhlash/academic-api'
import type { components as StudentSchemas } from '@mts241alikhlash/student-api'

export type Classroom = AcademicSchemas['schemas']['ClassroomDto']
export type StudentEnrollment = StudentSchemas['schemas']['EnrollmentDto']

export interface ClassroomQueryParams {
  academicYearId?: string
  gradeId?: string
  isActive?: boolean
  search?: string
}

export interface StudentEnrollmentQueryParams {
  studentId?: string
  classroomId?: string
  semesterId?: string
  academicYearId?: string
  status?: StudentSchemas['schemas']['EnrollmentStatus']
}
