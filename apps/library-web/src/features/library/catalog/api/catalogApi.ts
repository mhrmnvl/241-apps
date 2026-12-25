import {
  unwrap,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'
import { libraryClient } from '@/shared/api/clients'
import type {
  CreateCategoryInput,
  CreateCopyInput,
  CreateTitleInput,
  ListTitlesQuery,
  UpdateCategoryInput,
  UpdateCopyInput,
  UpdateTitleInput,
} from '../types'

export const catalogApi = {
  listCategories: () => unwrap(libraryClient.GET('/library/categories')),

  createCategory: (body: CreateCategoryInput) =>
    unwrap(libraryClient.POST('/library/categories', { body })),

  updateCategory: (id: string, body: UpdateCategoryInput) =>
    unwrap(
      libraryClient.PATCH('/library/categories/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  deleteCategory: (id: string) =>
    unwrap<void>(
      libraryClient.DELETE('/library/categories/{id}', {
        params: { path: { id } },
      }),
    ),

  listTitles: (query?: ListTitlesQuery) =>
    unwrapPage(libraryClient.GET('/library/titles', { params: { query } })),

  getTitle: (id: string) =>
    unwrap(
      libraryClient.GET('/library/titles/{id}', {
        params: { path: { id } },
      }),
    ),

  createTitle: (body: CreateTitleInput) =>
    unwrap(libraryClient.POST('/library/titles', { body })),

  updateTitle: (id: string, body: UpdateTitleInput) =>
    unwrap(
      libraryClient.PATCH('/library/titles/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  deleteTitle: (id: string) =>
    unwrap<void>(
      libraryClient.DELETE('/library/titles/{id}', {
        params: { path: { id } },
      }),
    ),

  listCopies: (titleId: string) =>
    unwrap(
      libraryClient.GET('/library/titles/{titleId}/copies', {
        params: { path: { titleId } },
      }),
    ),

  findCopyByCode: (copyCode: string) =>
    unwrap(
      libraryClient.GET('/library/copies/by-code/{copyCode}', {
        params: { path: { copyCode } },
      }),
    ),

  createCopy: (titleId: string, body: CreateCopyInput) =>
    unwrap(
      libraryClient.POST('/library/titles/{titleId}/copies', {
        params: { path: { titleId } },
        body,
      }),
    ),

  updateCopy: (id: string, body: UpdateCopyInput) =>
    unwrap(
      libraryClient.PATCH('/library/copies/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  deleteCopy: (id: string) =>
    unwrap<void>(
      libraryClient.DELETE('/library/copies/{id}', {
        params: { path: { id } },
      }),
    ),
}
