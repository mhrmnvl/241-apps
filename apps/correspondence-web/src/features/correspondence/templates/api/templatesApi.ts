import { correspondenceClient, unwrap } from '@/shared/api/clients'
import type {
  CreateCategoryPayload,
  CreateTemplatePayload,
  ListCategoriesQuery,
  ListTemplatesQuery,
  SetCategorySequencePayload,
  UpdateCategoryPayload,
  UpdateTemplatePayload,
} from '../types'

export const templatesApi = {
  listCategories: (query?: ListCategoriesQuery) =>
    unwrap(
      correspondenceClient.GET('/correspondence/categories', {
        params: { query },
      }),
    ),

  createCategory: (body: CreateCategoryPayload) =>
    unwrap(correspondenceClient.POST('/correspondence/categories', { body })),

  updateCategory: (id: string, body: UpdateCategoryPayload) =>
    unwrap(
      correspondenceClient.PATCH('/correspondence/categories/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  deleteCategory: (id: string) =>
    unwrap<void>(
      correspondenceClient.DELETE('/correspondence/categories/{id}', {
        params: { path: { id } },
      }),
    ),

  setCategorySequence: (id: string, body: SetCategorySequencePayload) =>
    unwrap(
      correspondenceClient.PUT('/correspondence/categories/{id}/sequence', {
        params: { path: { id } },
        body,
      }),
    ),

  listTemplates: (query?: ListTemplatesQuery) =>
    unwrap(
      correspondenceClient.GET('/correspondence/templates', {
        params: { query },
      }),
    ),

  getTemplate: (id: string) =>
    unwrap(
      correspondenceClient.GET('/correspondence/templates/{id}', {
        params: { path: { id } },
      }),
    ),

  createTemplate: (body: CreateTemplatePayload) =>
    unwrap(correspondenceClient.POST('/correspondence/templates', { body })),

  updateTemplate: (id: string, body: UpdateTemplatePayload) =>
    unwrap(
      correspondenceClient.PATCH('/correspondence/templates/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  deleteTemplate: (id: string) =>
    unwrap<void>(
      correspondenceClient.DELETE('/correspondence/templates/{id}', {
        params: { path: { id } },
      }),
    ),

  duplicateTemplate: (id: string) =>
    unwrap(
      correspondenceClient.POST('/correspondence/templates/{id}/duplicate', {
        params: { path: { id } },
      }),
    ),
}
