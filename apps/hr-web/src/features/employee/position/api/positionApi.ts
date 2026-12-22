import { hrClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  CreatePositionInput,
  Position,
  PositionQueryParams,
  UpdatePositionInput,
} from '../types'

export const positionApi = {
  list: (query?: PositionQueryParams) =>
    unwrapPage<Position>(hrClient.GET('/positions', { params: { query } })),

  listActiveAll: () =>
    fetchAllPages<Position>((page, limit) =>
      positionApi.list({ page, limit, isActive: true }),
    ),

  create: (body: CreatePositionInput) =>
    unwrap<Position>(hrClient.POST('/positions', { body })),

  update: (id: string, body: UpdatePositionInput) =>
    unwrap<Position>(
      hrClient.PATCH('/positions/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: async (id: string) => {
    const res = await hrClient.DELETE('/positions/{id}', {
      params: { path: { id } },
    })
    if (!res.response.ok) {
      await unwrap(Promise.resolve(res))
    }
  },
}
