import type { components } from '@mts241alikhlash/academic-api'

export type Subject = components['schemas']['SubjectDto']

export interface SubjectQueryParams {
  search?: string
}
