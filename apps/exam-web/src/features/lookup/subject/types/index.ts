import type { components } from '@mts241alikhlash/academic-api'

export type Subject = components['schemas']['SubjectDto']

export type Grade = components['schemas']['GradeDto']

export interface SubjectQueryParams {
  page?: number
  limit?: number
  search?: string
}
