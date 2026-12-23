import {
  assessmentClient,
  unwrap,
  unwrapPage,
  unwrapVoid,
} from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  ExamAdjustments,
  ExamAdjustmentScope,
  ExamScoreAdjustmentInput,
  ExamScoreDto,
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
    unwrapVoid(
      assessmentClient.PUT('/exam-scores/adjustments', {
        body: { ...scope, scores },
      }),
    ),
}
