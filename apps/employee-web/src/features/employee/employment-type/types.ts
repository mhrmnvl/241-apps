import type { components } from '@mts241alikhlash/employee-api'

export type EmploymentType = components['schemas']['EmploymentTypeDto']
export type CreateEmploymentTypeInput =
  components['schemas']['CreateEmploymentTypeInput']
export type UpdateEmploymentTypeInput =
  components['schemas']['UpdateEmploymentTypeInput']

export interface EmploymentTypeQuery {
  page?: number
  limit?: number
  search?: string
}
