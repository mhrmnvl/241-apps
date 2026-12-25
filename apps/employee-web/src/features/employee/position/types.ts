import type { components } from '@mts241alikhlash/employee-api'

export type Position = components['schemas']['PositionDto']
export type CreatePositionInput = components['schemas']['CreatePositionInput']
export type UpdatePositionInput = components['schemas']['UpdatePositionInput']

export interface PositionQueryParams {
  page?: number
  limit?: number
  search?: string
  categoryId?: string
  isActive?: boolean
}
