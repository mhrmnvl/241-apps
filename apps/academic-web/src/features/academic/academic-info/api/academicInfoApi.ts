import type { components } from '@mts241alikhlash/academic-api'
import { academicClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'

export type AcademicCalendarItem = components['schemas']['AcademicCalendarDto']
export type MySchedulesResponse = components['schemas']['MySchedulesDto']
export type ScheduleItem = components['schemas']['ScheduleDto']
export type TimeSlotItem = components['schemas']['TimeSlotDto']

export const academicInfoApi = {
  getMySchedules: (): Promise<MySchedulesResponse> =>
    unwrap<MySchedulesResponse>(academicClient.GET('/schedules/me')),

  getTimeSlots: async (): Promise<TimeSlotItem[]> => {
    const page = await unwrapPage<TimeSlotItem>(
      academicClient.GET('/time-slots'),
    )
    return page.data
  },

  getCalendars: (): Promise<AcademicCalendarItem[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<AcademicCalendarItem>(
        academicClient.GET('/academic-calendars', {
          params: { query: { page, limit } },
        }),
      ),
    ),
}
