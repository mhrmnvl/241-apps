import type { components } from '@mts241alikhlash/correspondence-api'

export type LetterLayoutType = components['schemas']['LetterLayoutType']
export type TemplateEntitySource = components['schemas']['TemplateEntitySource']

export type LetterCategoryWithSequence =
  components['schemas']['LetterCategoryWithSequence']
export type LetterCategory = LetterCategoryWithSequence
export type LetterCategoryBase = components['schemas']['LetterCategory']
export type CreateCategoryPayload = components['schemas']['CreateCategoryInput']
export type UpdateCategoryPayload = components['schemas']['UpdateCategoryInput']
export type SetCategorySequencePayload =
  components['schemas']['SetCategorySequenceInput']
export type CategorySequenceResult =
  components['schemas']['CategorySequenceResponse']

export type DecreeDecision = components['schemas']['DecreeDecision']
export type DecreeSections = components['schemas']['DecreeSections']
export type LetterTemplate = components['schemas']['LetterTemplate']
export type CreateTemplatePayload = components['schemas']['CreateTemplateInput']
export type UpdateTemplatePayload = components['schemas']['UpdateTemplateInput']

export interface ListCategoriesQuery {
  year?: number
  includeInactive?: boolean
}

export interface ListTemplatesQuery {
  categoryId?: string
  layoutType?: LetterLayoutType
  includeInactive?: boolean
  search?: string
}
