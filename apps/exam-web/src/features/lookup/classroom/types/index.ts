import type { components as AcademicComponents } from '@mts241alikhlash/academic-api'
import type { components as StudentComponents } from '@mts241alikhlash/student-api'

export type Classroom = AcademicComponents['schemas']['ClassroomDto']

export type Grade = AcademicComponents['schemas']['GradeDto']

export type StudentEnrollment = StudentComponents['schemas']['EnrollmentDto']

export type Student = StudentComponents['schemas']['StudentDto']

export type EnrollmentStatus = StudentComponents['schemas']['EnrollmentStatus']

export interface ClassroomQueryParams {
  page?: number
  limit?: number
  academicYearId?: string
  gradeId?: string
  search?: string
  isActive?: boolean
}

export interface EnrollmentQueryParams {
  page?: number
  limit?: number
  studentId?: string
  classroomId?: string
  semesterId?: string
  academicYearId?: string
  status?: EnrollmentStatus
}

export interface StudentQueryParams {
  page?: number
  limit?: number
  semesterId?: string
  classroomId?: string
  search?: string
  isActive?: boolean
}
