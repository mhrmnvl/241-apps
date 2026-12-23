import { academicClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type { CreateGradePayload, Grade, UpdateGradePayload } from '../types'

export const gradeApi = {
  list: (search?: string): Promise<Grade[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<Grade>(
        academicClient.GET('/grades', {
          params: {
            query: {
              page,
              limit,
              ...(search ? { search } : {}),
            },
          },
        }),
      ),
    ),

  getById: (id: string): Promise<Grade> =>
    unwrap<Grade>(
      academicClient.GET('/grades/{id}', {
        params: { path: { id } },
      }),
    ),

  create: (body: CreateGradePayload): Promise<Grade> =>
    unwrap<Grade>(academicClient.POST('/grades', { body })),

  update: (id: string, body: UpdateGradePayload): Promise<Grade> =>
    unwrap<Grade>(
      academicClient.PATCH('/grades/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string): Promise<void> =>
    unwrap<void>(
      academicClient.DELETE('/grades/{id}', {
        params: { path: { id } },
      }),
    ),
}
