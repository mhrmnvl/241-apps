import { academicClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  CreateCurriculumPayload,
  Curriculum,
  CurriculumDetail,
  UpdateCurriculumPayload,
} from '../types'

export const curriculumApi = {
  list: (academicYearId?: string): Promise<Curriculum[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<Curriculum>(
        academicClient.GET('/curricula', {
          params: {
            query: {
              page,
              limit,
              ...(academicYearId ? { academicYearId } : {}),
            },
          },
        }),
      ),
    ),

  getById: (id: string): Promise<CurriculumDetail> =>
    unwrap<CurriculumDetail>(
      academicClient.GET('/curricula/{id}', {
        params: { path: { id } },
      }),
    ),

  create: (body: CreateCurriculumPayload): Promise<Curriculum> =>
    unwrap<Curriculum>(academicClient.POST('/curricula', { body })),

  update: (id: string, body: UpdateCurriculumPayload): Promise<Curriculum> =>
    unwrap<Curriculum>(
      academicClient.PATCH('/curricula/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string): Promise<void> =>
    unwrap<void>(
      academicClient.DELETE('/curricula/{id}', {
        params: { path: { id } },
      }),
    ),
}
