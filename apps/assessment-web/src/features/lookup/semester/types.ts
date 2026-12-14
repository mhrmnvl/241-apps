import type { components } from '@mts241alikhlash/academic-api'

export type Semester = components['schemas']['SemesterDto']

export interface SemesterQueryParams {
  academicYearId?: string
  isActive?: boolean
  search?: string
}
