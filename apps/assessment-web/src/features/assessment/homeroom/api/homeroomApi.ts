import { assessmentClient, unwrap } from '@/shared/api/clients'
import type {
  HomeroomDataDto,
  HomeroomStudentInput,
  LeggerDto,
  RaporPrintDataDto,
  SupervisedClassroom,
} from '../types'

export const homeroomApi = {
  getClassrooms: (semesterId?: string): Promise<SupervisedClassroom[]> =>
    unwrap(
      assessmentClient.GET('/homeroom/classrooms', {
        params: { query: semesterId ? { semesterId } : undefined },
      }),
    ),

  getLegger: (classroomId: string, semesterId?: string): Promise<LeggerDto> =>
    unwrap(
      assessmentClient.GET('/homeroom/classrooms/{classroomId}/legger', {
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

  getIdentity: (
    classroomId: string,
    semesterId?: string,
  ): Promise<RaporPrintDataDto> =>
    unwrap(
      assessmentClient.GET(
        '/report-card-formats/classrooms/{classroomId}/data',
        {
          params: {
            path: { classroomId },
            query: {
              ...(semesterId ? { semesterId } : {}),
              part: 'identitas',
            },
          },
        },
      ),
    ),
}
