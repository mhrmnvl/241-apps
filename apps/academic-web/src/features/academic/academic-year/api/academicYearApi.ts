import { academicClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  AcademicYear,
  CreateAcademicYearPayload,
  UpdateAcademicYearPayload,
} from '../types'

export const academicYearApi = {
  list: (): Promise<AcademicYear[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<AcademicYear>(
        academicClient.GET('/academic-years', {
          params: { query: { page, limit } },
        }),
      ),
    ),

  getById: (id: string): Promise<AcademicYear> =>
    unwrap<AcademicYear>(
      academicClient.GET('/academic-years/{id}', {
        params: { path: { id } },
      }),
    ),

  create: (body: CreateAcademicYearPayload): Promise<AcademicYear> =>
    unwrap<AcademicYear>(academicClient.POST('/academic-years', { body })),

  update: (
    id: string,
    body: UpdateAcademicYearPayload,
  ): Promise<AcademicYear> =>
    unwrap<AcademicYear>(
      academicClient.PATCH('/academic-years/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string): Promise<void> =>
    unwrap<void>(
      academicClient.DELETE('/academic-years/{id}', {
        params: { path: { id } },
      }),
    ),

  activate: (id: string): Promise<AcademicYear> =>
    unwrap<AcademicYear>(
      academicClient.PATCH('/academic-years/{id}/activate', {
        params: { path: { id } },
      }),
    ),

  deactivate: (id: string): Promise<AcademicYear> =>
    unwrap<AcademicYear>(
      academicClient.PATCH('/academic-years/{id}/deactivate', {
        params: { path: { id } },
      }),
    ),
}
