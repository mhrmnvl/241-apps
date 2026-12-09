import { templatesApi } from '../api/templatesApi'
import type {
  CategorySequenceResult,
  CreateCategoryPayload,
  CreateTemplatePayload,
  DecreeDecision,
  DecreeSections,
  LetterCategory,
  LetterCategoryBase,
  LetterCategoryWithSequence,
  LetterLayoutType,
  LetterTemplate,
  ListCategoriesQuery,
  ListTemplatesQuery,
  SetCategorySequencePayload,
  TemplateEntitySource,
  UpdateCategoryPayload,
  UpdateTemplatePayload,
} from '../types'

export type {
  CategorySequenceResult,
  CreateCategoryPayload,
  CreateTemplatePayload,
  DecreeDecision,
  DecreeSections,
  LetterCategory,
  LetterCategoryBase,
  LetterCategoryWithSequence,
  LetterLayoutType,
  LetterTemplate,
  ListCategoriesQuery,
  ListTemplatesQuery,
  SetCategorySequencePayload,
  TemplateEntitySource,
  UpdateCategoryPayload,
  UpdateTemplatePayload,
}

export const templatesService = {
  listCategories: (
    query?: ListCategoriesQuery,
  ): Promise<LetterCategoryWithSequence[]> =>
    templatesApi.listCategories(query),

  createCategory: (
    payload: CreateCategoryPayload,
  ): Promise<LetterCategoryBase> => templatesApi.createCategory(payload),

  updateCategory: (
    id: string,
    payload: UpdateCategoryPayload,
  ): Promise<LetterCategoryBase> => templatesApi.updateCategory(id, payload),

  deleteCategory: (id: string): Promise<void> =>
    templatesApi.deleteCategory(id),

  setCategorySequence: (
    id: string,
    payload: SetCategorySequencePayload,
  ): Promise<CategorySequenceResult> =>
    templatesApi.setCategorySequence(id, payload),

  listTemplates: (query?: ListTemplatesQuery): Promise<LetterTemplate[]> =>
    templatesApi.listTemplates(query),

  getTemplate: (id: string): Promise<LetterTemplate> =>
    templatesApi.getTemplate(id),

  createTemplate: (payload: CreateTemplatePayload): Promise<LetterTemplate> =>
    templatesApi.createTemplate(payload),

  updateTemplate: (
    id: string,
    payload: UpdateTemplatePayload,
  ): Promise<LetterTemplate> => templatesApi.updateTemplate(id, payload),

  deleteTemplate: (id: string): Promise<void> =>
    templatesApi.deleteTemplate(id),

  duplicateTemplate: (id: string): Promise<LetterTemplate> =>
    templatesApi.duplicateTemplate(id),
}
