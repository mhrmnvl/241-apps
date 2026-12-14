import { assessmentClient, unwrap } from '@/shared/api/clients'
import type {
  AssessmentWeight,
  ReplaceAssessmentWeightsPayload,
} from '../types'

export const assessmentWeightApi = {
  getWeights: (teachingAssignmentId: string): Promise<AssessmentWeight[]> =>
    unwrap(
      assessmentClient.GET('/assessment-weights', {
        params: { query: { teachingAssignmentId } },
      }),
    ),

  replaceWeights: (
    body: ReplaceAssessmentWeightsPayload,
  ): Promise<AssessmentWeight[]> =>
    unwrap(assessmentClient.PUT('/assessment-weights', { body })),
}
