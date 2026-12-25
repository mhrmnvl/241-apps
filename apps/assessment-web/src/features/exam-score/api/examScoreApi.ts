import { assessmentClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  ExamAdjustments,
  ExamAdjustmentScope,
  ExamScoreAdjustmentInput,
  ExamScoreDto,
  ExamScoreGroup,
  ExamScoreQuery,
} from '../types'

export const examScoreApi = {
  getScores: (params?: ExamScoreQuery) =>
    unwrapPage(
      assessmentClient.GET('/exam-scores', {
        params: { query: params },
      }),
    ),

  listAllScores: (
    params?: Omit<ExamScoreQuery, 'page' | 'limit'>,
  ): Promise<ExamScoreDto[]> =>
    fetchAllPages((page, limit) =>
      examScoreApi.getScores({ ...params, page, limit }),
    ),

  listGroups: (semesterId: string): Promise<ExamScoreGroup[]> =>
    unwrap(
      assessmentClient.GET('/exam-scores/groups', {
        params: { query: semesterId ? { semesterId } : {} },
      }),
    ),

  getAdjustments: (params: ExamAdjustmentScope): Promise<ExamAdjustments> =>
    unwrap(
      assessmentClient.GET('/exam-scores/adjustments', {
        params: { query: params },
      }),
    ),

  saveAdjustments: (
    scope: ExamAdjustmentScope,
    scores: ExamScoreAdjustmentInput[],
  ): Promise<void> =>
    unwrap(
      assessmentClient.PUT('/exam-scores/adjustments', {
        body: { ...scope, scores },
      }),
    ),
}
