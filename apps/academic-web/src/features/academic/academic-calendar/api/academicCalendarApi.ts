import { academicClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  CalendarCreatePayload,
  CalendarEventData,
  CalendarQueryParams,
  CalendarUpdatePayload,
} from '../types'

export const academicCalendarApi = {
  list: (
    params?: Omit<CalendarQueryParams, 'page' | 'limit'>,
  ): Promise<CalendarEventData[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<CalendarEventData>(
        academicClient.GET('/academic-calendars', {
          params: { query: { ...params, page, limit } },
        }),
      ),
    ),

  getById: (id: string): Promise<CalendarEventData> =>
    unwrap<CalendarEventData>(
      academicClient.GET('/academic-calendars/{id}', {
        params: { path: { id } },
      }),
    ),

  create: (body: CalendarCreatePayload): Promise<CalendarEventData> =>
    unwrap<CalendarEventData>(
      academicClient.POST('/academic-calendars', { body }),
    ),

  update: (
    id: string,
    body: CalendarUpdatePayload,
  ): Promise<CalendarEventData> =>
    unwrap<CalendarEventData>(
      academicClient.PATCH('/academic-calendars/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string): Promise<void> =>
    unwrap<void>(
      academicClient.DELETE('/academic-calendars/{id}', {
        params: { path: { id } },
      }),
    ),

  setPublic: (ids: string[], isPublic: boolean): Promise<void> =>
    unwrap<void>(
      academicClient.PATCH('/academic-calendars/bulk', {
        body: { ids, isPublic },
      }),
    ),

  removeBulk: (ids: string[]): Promise<void> =>
    unwrap<void>(
      academicClient.DELETE('/academic-calendars/bulk', {
        body: { ids },
      }),
    ),
}
