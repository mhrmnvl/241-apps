import { assessmentClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  BulkUpsertStudentScorePayload,
  StudentScoreBulkResult,
  StudentScoreItem,
  StudentScoreRosterResponse,
} from '../types'

export const studentScoreApi = {
  listScores: (params?: {
    semesterId?: string
    enrollmentId?: string
  }): Promise<StudentScoreItem[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage(
        assessmentClient.GET('/student-scores', {
          params: { query: { ...params, page, limit } },
        }),
      ),
    ),

  listMyScores: (params?: {
    semesterId?: string
    enrollmentId?: string
  }): Promise<StudentScoreItem[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage(
        assessmentClient.GET('/student-scores/me', {
          params: { query: { ...params, page, limit } },
        }),
      ),
    ),

  getRoster: (assessmentItemId: string): Promise<StudentScoreRosterResponse> =>
    unwrap(
      assessmentClient.GET('/student-scores/roster', {
        params: { query: { assessmentItemId } },
      }),
    ),

  bulkUpsertScores: (
    payload: BulkUpsertStudentScorePayload,
  ): Promise<StudentScoreBulkResult> =>
    unwrap(assessmentClient.POST('/student-scores/bulk', { body: payload })),

  bulkUpsertAssignedScores: (
    payload: BulkUpsertStudentScorePayload,
  ): Promise<StudentScoreBulkResult> =>
    unwrap(
      assessmentClient.POST('/student-scores/assigned/bulk', { body: payload }),
    ),
}
