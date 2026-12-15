import { assessmentClient, unwrap } from '@/shared/api/clients'
import type {
  CocurricularClassroom,
  CocurricularDetail,
  CocurricularDimension,
  CocurricularLevelInput,
} from '../types'

export const cocurricularApi = {
  dimensions: (): Promise<CocurricularDimension[]> =>
    unwrap(assessmentClient.GET('/cocurricular-scores/dimensions')),

  classrooms: (semesterId?: string): Promise<CocurricularClassroom[]> =>
    unwrap(
      assessmentClient.GET('/cocurricular-scores/classrooms', {
        params: { query: semesterId ? { semesterId } : undefined },
      }),
    ),

  detail: (
    classroomId: string,
    semesterId?: string,
  ): Promise<CocurricularDetail> =>
    unwrap(
      assessmentClient.GET('/cocurricular-scores/classrooms/{classroomId}', {
        params: {
          path: { classroomId },
          query: semesterId ? { semesterId } : undefined,
        },
      }),
    ),

  createActivity: (
    classroomId: string,
    body: { dimension: string; description: string },
    semesterId?: string,
  ): Promise<CocurricularDetail> =>
    unwrap(
      assessmentClient.POST(
        '/cocurricular-scores/classrooms/{classroomId}/activities',
        {
          params: {
            path: { classroomId },
            query: semesterId ? { semesterId } : undefined,
          },
          body,
        },
      ),
    ),

  updateActivity: (
    id: string,
    body: { dimension?: string; description?: string },
  ): Promise<CocurricularDetail> =>
    unwrap(
      assessmentClient.PATCH('/cocurricular-scores/activities/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  deleteActivity: (id: string): Promise<CocurricularDetail> =>
    unwrap(
      assessmentClient.DELETE('/cocurricular-scores/activities/{id}', {
        params: { path: { id } },
      }),
    ),

  saveScores: (
    id: string,
    scores: CocurricularLevelInput[],
  ): Promise<CocurricularDetail> =>
    unwrap(
      assessmentClient.PUT('/cocurricular-scores/activities/{id}/scores', {
        params: { path: { id } },
        body: { scores },
      }),
    ),
}
