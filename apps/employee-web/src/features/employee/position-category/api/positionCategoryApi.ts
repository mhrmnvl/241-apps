import { employeeClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  CreatePositionCategoryInput,
  PositionCategory,
  PositionCategoryQuery,
  UpdatePositionCategoryInput,
} from '../types'

export const positionCategoryApi = {
  list: (query?: PositionCategoryQuery) =>
    unwrapPage<PositionCategory>(
      employeeClient.GET('/position-categories', { params: { query } }),
    ),

  listAll: () =>
    fetchAllPages<PositionCategory>((page, limit) =>
      positionCategoryApi.list({ page, limit }),
    ),

  create: (body: CreatePositionCategoryInput) =>
    unwrap<PositionCategory>(
      employeeClient.POST('/position-categories', { body }),
    ),

  update: (id: string, body: UpdatePositionCategoryInput) =>
    unwrap<PositionCategory>(
      employeeClient.PATCH('/position-categories/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: async (id: string) => {
    const res = await employeeClient.DELETE('/position-categories/{id}', {
      params: { path: { id } },
    })
    if (!res.response.ok) {
      await unwrap(Promise.resolve(res))
    }
  },
}
