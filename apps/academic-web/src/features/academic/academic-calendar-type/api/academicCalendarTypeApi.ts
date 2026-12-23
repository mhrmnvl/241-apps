import { academicClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  AcademicCalendarType,
  CreateAcademicCalendarTypePayload,
  UpdateAcademicCalendarTypePayload,
} from '../types'

export const academicCalendarTypeApi = {
  list: (): Promise<AcademicCalendarType[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<AcademicCalendarType>(
        academicClient.GET('/academic-calendar-types', {
          params: { query: { page, limit } },
        }),
      ),
    ),

  getById: (id: string): Promise<AcademicCalendarType> =>
    unwrap<AcademicCalendarType>(
      academicClient.GET('/academic-calendar-types/{id}', {
        params: { path: { id } },
      }),
    ),

  create: (
    body: CreateAcademicCalendarTypePayload,
  ): Promise<AcademicCalendarType> =>
    unwrap<AcademicCalendarType>(
      academicClient.POST('/academic-calendar-types', { body }),
    ),

  update: (
    id: string,
    body: UpdateAcademicCalendarTypePayload,
  ): Promise<AcademicCalendarType> =>
    unwrap<AcademicCalendarType>(
      academicClient.PATCH('/academic-calendar-types/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string): Promise<void> =>
    unwrap<void>(
      academicClient.DELETE('/academic-calendar-types/{id}', {
        params: { path: { id } },
      }),
    ),
}
