import { assessmentClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  Attendance,
  AttendanceClassroom,
  AttendanceQueryParams,
  AttendanceRecapQueryParams,
  AttendanceSuggestionResult,
  AttendanceTrendPoint,
  AttendanceTrendQueryParams,
  BulkUpsertAttendancePayload,
  ClassAttendanceRecap,
  BulkUpsertAttendanceResult,
} from '../types'

export const attendanceApi = {
  listAttendances: (params?: AttendanceQueryParams): Promise<Attendance[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage(
        assessmentClient.GET('/attendances', {
          params: { query: { ...params, page, limit } },
        }),
      ),
    ),

  listClassrooms: (semesterId: string): Promise<AttendanceClassroom[]> =>
    unwrap(
      assessmentClient.GET('/attendances/classrooms', {
        params: { query: { semesterId } },
      }),
    ),

  listMyAttendances: (params?: AttendanceQueryParams): Promise<Attendance[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage(
        assessmentClient.GET('/attendances/me', {
          params: { query: { ...params, page, limit } },
        }),
      ),
    ),

  bulkUpsertAttendances: (
    payload: BulkUpsertAttendancePayload,
  ): Promise<BulkUpsertAttendanceResult> =>
    unwrap(assessmentClient.POST('/attendances/bulk', { body: payload })),

  getRecap: (
    params: AttendanceRecapQueryParams,
  ): Promise<ClassAttendanceRecap> =>
    unwrap(
      assessmentClient.GET('/attendances/recap', {
        params: { query: params },
      }),
    ),

  getMonthlyTrend: (
    params: AttendanceTrendQueryParams,
  ): Promise<AttendanceTrendPoint[]> =>
    unwrap(
      assessmentClient.GET('/attendances/recap/trend', {
        params: { query: params },
      }),
    ),

  getGateSuggestions: (params: {
    classroomId: string
    semesterId: string
    date: string
  }): Promise<AttendanceSuggestionResult> =>
    unwrap(
      assessmentClient.GET('/attendances/suggestions', {
        params: { query: params },
      }),
    ),
}
