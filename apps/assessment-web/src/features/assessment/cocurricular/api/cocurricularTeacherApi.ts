import type { components } from '@mts241alikhlash/employee-api'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import {
  assessmentClient,
  employeeClient,
  unwrap,
  unwrapPage,
} from '@/shared/api/clients'

export type TeacherOption = components['schemas']['EmployeeOptionDto']

function target(classroomId: string, semesterId: string) {
  return {
    path: { classroomId },
    query: semesterId ? { semesterId } : undefined,
  }
}

export const cocurricularTeacherApi = {
  candidates: (): Promise<TeacherOption[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<TeacherOption>(
        employeeClient.GET('/employees/options', {
          params: { query: { page, limit } },
        }),
      ),
    ),

  assigned: (classroomId: string, semesterId: string): Promise<string[]> =>
    unwrap(
      assessmentClient.GET(
        '/cocurricular-scores/classrooms/{classroomId}/teachers',
        { params: target(classroomId, semesterId) },
      ),
    ),

  save: (
    classroomId: string,
    semesterId: string,
    employeeIds: string[],
  ): Promise<string[]> =>
    unwrap(
      assessmentClient.PUT(
        '/cocurricular-scores/classrooms/{classroomId}/teachers',
        {
          params: target(classroomId, semesterId),
          body: { employeeIds },
        },
      ),
    ),
}
