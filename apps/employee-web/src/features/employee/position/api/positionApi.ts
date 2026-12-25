import { employeeClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  CreatePositionInput,
  Position,
  PositionQueryParams,
  UpdatePositionInput,
} from '../types'

export const positionApi = {
  list: (query?: PositionQueryParams) =>
    unwrapPage<Position>(
      employeeClient.GET('/positions', { params: { query } }),
    ),

  listActiveAll: () =>
    fetchAllPages<Position>((page, limit) =>
      positionApi.list({ page, limit, isActive: true }),
    ),

  create: (body: CreatePositionInput) =>
    unwrap<Position>(employeeClient.POST('/positions', { body })),

  update: (id: string, body: UpdatePositionInput) =>
    unwrap<Position>(
      employeeClient.PATCH('/positions/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: async (id: string) => {
    const res = await employeeClient.DELETE('/positions/{id}', {
      params: { path: { id } },
    })
    if (!res.response.ok) {
      await unwrap(Promise.resolve(res))
    }
  },
}
