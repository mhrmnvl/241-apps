import { studentClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  CreateParentPayload,
  Parent,
  ParentListParams,
  UpdateParentPayload,
} from '../types'

export const parentApi = {
  list(params?: ParentListParams) {
    return unwrapPage(
      studentClient.GET('/parents', {
        params: {
          query: {
            page: params?.page,
            limit: params?.limit,
            search: params?.search || undefined,
            occupationId: params?.occupationId || undefined,
          },
        },
      }),
    )
  },

  listAll(): Promise<Parent[]> {
    return fetchAllPages((page, limit) => parentApi.list({ page, limit }))
  },

  create(body: CreateParentPayload) {
    return unwrap(studentClient.POST('/parents', { body }))
  },

  update(id: string, body: UpdateParentPayload) {
    return unwrap(
      studentClient.PATCH('/parents/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  remove(id: string) {
    return unwrap(
      studentClient.DELETE('/parents/{id}', {
        params: { path: { id } },
      }),
    )
  },
}
