import { academicClient, assessmentClient, unwrap } from '@/shared/api/clients'
import type {
  ExtracurricularScore,
  ExtracurricularScoreInput,
  ExtracurricularScoreSummary,
} from '../types'

export const extracurricularApi = {
  list: (
    semesterId?: string,
    options?: { mineOnly?: boolean },
  ): Promise<ExtracurricularScoreSummary[]> => {
    const query = {
      ...(semesterId ? { semesterId } : {}),
      ...(options?.mineOnly ? { mineOnly: true } : {}),
    }
    return unwrap(
      assessmentClient.GET('/extracurricular-scores', {
        params: { query: Object.keys(query).length > 0 ? query : undefined },
      }),
    )
  },

  scores: (id: string, semesterId?: string): Promise<ExtracurricularScore[]> =>
    unwrap(
      assessmentClient.GET('/extracurricular-scores/{id}', {
        params: {
          path: { id },
          query: semesterId ? { semesterId } : undefined,
        },
      }),
    ),

  save: (
    id: string,
    scores: ExtracurricularScoreInput[],
    semesterId?: string,
  ): Promise<ExtracurricularScore[]> =>
    unwrap(
      assessmentClient.PUT('/extracurricular-scores/{id}', {
        params: {
          path: { id },
          query: semesterId ? { semesterId } : undefined,
        },
        body: { scores },
      }),
    ),

  members: (id: string, semesterId: string): Promise<string[]> =>
    unwrap(
      academicClient.GET('/extracurriculars/{id}/members', {
        params: { path: { id }, query: { semesterId } },
      }),
    ),

  saveMembers: (
    id: string,
    semesterId: string,
    enrollmentIds: string[],
    expectedEnrollmentIds: string[],
  ): Promise<string[]> =>
    unwrap(
      academicClient.PUT('/extracurriculars/{id}/members', {
        params: { path: { id }, query: { semesterId } },
        body: { enrollmentIds, expectedEnrollmentIds },
      }),
    ),
}
