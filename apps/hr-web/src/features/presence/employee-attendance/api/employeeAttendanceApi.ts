import { presenceClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  CreateDailyPresenceInput,
  DailyPresence,
  DailyPresenceDetail,
  DailyPresenceItem,
  MyDailyPresence,
  PresenceDayStatus,
  PresenceRecap,
  PresenceRecapExportRow,
  UpdateDailyPresenceInput,
} from '../types'

export const employeeAttendanceApi = {
  listByDate(
    date: string,
    status?: PresenceDayStatus,
  ): Promise<DailyPresenceItem[]> {
    return fetchAllPages<DailyPresenceItem>((page, limit) =>
      unwrapPage<DailyPresenceItem>(
        presenceClient.GET('/presence/daily-records', {
          params: {
            query: {
              date,
              subjectType: 'EMPLOYEE',
              status,
              page,
              limit,
            },
          },
        }),
      ),
    )
  },

  getDetail(id: string): Promise<DailyPresenceDetail> {
    return unwrap(
      presenceClient.GET('/presence/daily-records/{id}', {
        params: { path: { id } },
      }),
    )
  },

  createManual(body: CreateDailyPresenceInput): Promise<DailyPresence> {
    return unwrap(presenceClient.POST('/presence/daily-records', { body }))
  },

  correct(id: string, body: UpdateDailyPresenceInput): Promise<DailyPresence> {
    return unwrap(
      presenceClient.PATCH('/presence/daily-records/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  getRecap(year: number, month: number): Promise<PresenceRecap> {
    return unwrap(
      presenceClient.GET('/presence/daily-records/recap', {
        params: {
          query: { year, month, subjectType: 'EMPLOYEE' },
        },
      }),
    )
  },

  exportRecap(year: number, month: number): Promise<PresenceRecapExportRow[]> {
    return unwrap(
      presenceClient.GET('/presence/daily-records/recap/export', {
        params: {
          query: { year, month, subjectType: 'EMPLOYEE' },
        },
      }),
    )
  },

  getMine(year?: number, month?: number): Promise<MyDailyPresence> {
    return unwrap(
      presenceClient.GET('/presence/daily-records/me', {
        params: { query: { year, month } },
      }),
    )
  },
}
