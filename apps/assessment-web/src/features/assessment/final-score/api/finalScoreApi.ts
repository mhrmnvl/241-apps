import { assessmentClient, unwrap, unwrapVoid } from '@/shared/api/clients'
import type {
  ClassFinalScoresDto,
  ManualScoreInput,
  ScoreSubmissionResultDto,
  SubjectFinalScorePrintDto,
  SupervisedClassroom,
} from '../types'

export const finalScoreApi = {
  getClassrooms: (semesterId?: string): Promise<SupervisedClassroom[]> =>
    unwrap(
      assessmentClient.GET('/final-scores/classrooms', {
        params: { query: semesterId ? { semesterId } : undefined },
      }),
    ),

  getClassroom: (
    classroomId: string,
    semesterId?: string,
  ): Promise<ClassFinalScoresDto> =>
    unwrap(
      assessmentClient.GET('/final-scores/classrooms/{classroomId}', {
        params: {
          path: { classroomId },
          query: semesterId ? { semesterId } : undefined,
        },
      }),
    ),

  getSubject: (
    classroomId: string,
    subjectId: string,
    semesterId?: string,
  ): Promise<SubjectFinalScorePrintDto> =>
    unwrap(
      assessmentClient.GET(
        '/final-scores/classrooms/{classroomId}/subjects/{subjectId}',
        {
          params: {
            path: { classroomId, subjectId },
            query: semesterId ? { semesterId } : undefined,
          },
        },
      ),
    ),

  saveManual: (
    classroomId: string,
    subjectId: string,
    scores: ManualScoreInput[],
    semesterId?: string,
  ): Promise<void> =>
    unwrapVoid(
      assessmentClient.PUT(
        '/final-scores/classrooms/{classroomId}/subjects/{subjectId}/manual',
        {
          params: {
            path: { classroomId, subjectId },
            query: semesterId ? { semesterId } : undefined,
          },
          body: { scores },
        },
      ),
    ),

  submit: (
    classroomId: string,
    subjectId: string,
    semesterId?: string,
  ): Promise<ScoreSubmissionResultDto> =>
    unwrap(
      assessmentClient.POST(
        '/final-scores/classrooms/{classroomId}/subjects/{subjectId}/submissions',
        {
          params: {
            path: { classroomId, subjectId },
            query: semesterId ? { semesterId } : undefined,
          },
        },
      ),
    ),
}
