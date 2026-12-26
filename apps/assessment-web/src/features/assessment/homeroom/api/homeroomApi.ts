import { assessmentClient, unwrap } from '@/shared/api/clients'
import type {
  HomeroomDataDto,
  HomeroomStudentInput,
  LedgerDto,
  ReportCardPrintDataDto,
  SupervisedClassroom,
} from '../types'

export const homeroomApi = {
  getClassrooms: (
    semesterId?: string,
    options?: { mineOnly?: boolean },
  ): Promise<SupervisedClassroom[]> => {
    const query = {
      ...(semesterId ? { semesterId } : {}),
      ...(options?.mineOnly ? { mineOnly: true } : {}),
    }
    return unwrap(
      assessmentClient.GET('/homeroom/classrooms', {
        params: { query: Object.keys(query).length > 0 ? query : undefined },
      }),
    )
  },

  getLedger: (classroomId: string, semesterId?: string): Promise<LedgerDto> =>
    unwrap(
      assessmentClient.GET('/homeroom/classrooms/{classroomId}/ledger', {
        params: {
          path: { classroomId },
          query: semesterId ? { semesterId } : undefined,
        },
      }),
    ),

  getData: (
    classroomId: string,
    semesterId?: string,
  ): Promise<HomeroomDataDto> =>
    unwrap(
      assessmentClient.GET('/homeroom/classrooms/{classroomId}/data', {
        params: {
          path: { classroomId },
          query: semesterId ? { semesterId } : undefined,
        },
      }),
    ),

  saveData: (
    classroomId: string,
    students: HomeroomStudentInput[],
    semesterId?: string,
  ): Promise<{ saved: number }> =>
    unwrap(
      assessmentClient.PUT('/homeroom/classrooms/{classroomId}/data', {
        params: {
          path: { classroomId },
          query: semesterId ? { semesterId } : undefined,
        },
        body: { students },
      }),
    ),

  lockClassroom: (classroomId: string, semesterId?: string) =>
    unwrap(
      assessmentClient.POST('/homeroom/classrooms/{classroomId}/lock', {
        params: {
          path: { classroomId },
          query: semesterId ? { semesterId } : undefined,
        },
      }),
    ),

  unlockClassroom: (classroomId: string, semesterId?: string) =>
    unwrap(
      assessmentClient.POST('/homeroom/classrooms/{classroomId}/unlock', {
        params: {
          path: { classroomId },
          query: semesterId ? { semesterId } : undefined,
        },
      }),
    ),

  getIdentity: (
    classroomId: string,
    semesterId?: string,
  ): Promise<ReportCardPrintDataDto> =>
    unwrap(
      assessmentClient.GET(
        '/report-card-formats/classrooms/{classroomId}/data',
        {
          params: {
            path: { classroomId },
            query: {
              ...(semesterId ? { semesterId } : {}),
              part: 'identity',
            },
          },
        },
      ),
    ),
}
