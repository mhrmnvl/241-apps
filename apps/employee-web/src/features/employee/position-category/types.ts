import type { components } from '@mts241alikhlash/employee-api'

export type PositionCategory = components['schemas']['PositionCategoryDto']
export type CreatePositionCategoryInput =
  components['schemas']['CreatePositionCategoryInput']
export type UpdatePositionCategoryInput =
  components['schemas']['UpdatePositionCategoryInput']

export interface PositionCategoryQuery {
  page?: number
  limit?: number
  search?: string
}
