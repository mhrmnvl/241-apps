import { catalogApi } from '../api/catalogApi'
import type {
  CreateCategoryInput,
  CreateCopyInput,
  CreateTitleInput,
  ListTitlesQuery,
  UpdateCategoryInput,
  UpdateCopyInput,
  UpdateTitleInput,
} from '../types'

export const catalogService = {
  listCategories: () => catalogApi.listCategories(),
  createCategory: (payload: CreateCategoryInput) =>
    catalogApi.createCategory(payload),
  updateCategory: (id: string, payload: UpdateCategoryInput) =>
    catalogApi.updateCategory(id, payload),
  deleteCategory: async (id: string): Promise<void> => {
    await catalogApi.deleteCategory(id)
  },
  listTitles: (query?: ListTitlesQuery) => catalogApi.listTitles(query),
  getTitle: (id: string) => catalogApi.getTitle(id),
  createTitle: (payload: CreateTitleInput) => catalogApi.createTitle(payload),
  updateTitle: (id: string, payload: UpdateTitleInput) =>
    catalogApi.updateTitle(id, payload),
  deleteTitle: async (id: string): Promise<void> => {
    await catalogApi.deleteTitle(id)
  },
  listCopies: (titleId: string) => catalogApi.listCopies(titleId),
  findCopyByCode: (code: string) => catalogApi.findCopyByCode(code),
  createCopy: (titleId: string, payload: CreateCopyInput) =>
    catalogApi.createCopy(titleId, payload),
  updateCopy: (id: string, payload: UpdateCopyInput) =>
    catalogApi.updateCopy(id, payload),
  deleteCopy: async (id: string): Promise<void> => {
    await catalogApi.deleteCopy(id)
  },
}
