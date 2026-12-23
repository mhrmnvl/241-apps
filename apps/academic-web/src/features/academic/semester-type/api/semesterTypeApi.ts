import { academicClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  CreateSemesterTypePayload,
  SemesterType,
  UpdateSemesterTypePayload,
} from '../types'

export const semesterTypeApi = {
  list: (): Promise<SemesterType[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<SemesterType>(
        academicClient.GET('/semester-types', {
          params: { query: { page, limit } },
        }),
      ),
    ),

  getById: (id: string): Promise<SemesterType> =>
    unwrap<SemesterType>(
      academicClient.GET('/semester-types/{id}', {
        params: { path: { id } },
      }),
    ),

  create: (body: CreateSemesterTypePayload): Promise<SemesterType> =>
    unwrap<SemesterType>(academicClient.POST('/semester-types', { body })),

  update: (
    id: string,
    body: UpdateSemesterTypePayload,
  ): Promise<SemesterType> =>
    unwrap<SemesterType>(
      academicClient.PATCH('/semester-types/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string): Promise<void> =>
    unwrap<void>(
      academicClient.DELETE('/semester-types/{id}', {
        params: { path: { id } },
      }),
    ),
}
