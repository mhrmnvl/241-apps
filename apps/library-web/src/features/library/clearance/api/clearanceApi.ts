import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { libraryClient } from '@/shared/api/clients'

export const clearanceApi = {
  getClassroom: (classroomId: string, semesterId?: string) =>
    unwrap(
      libraryClient.GET('/library/clearance/classrooms/{classroomId}', {
        params: {
          path: { classroomId },
          query: semesterId ? { semesterId } : undefined,
        },
      }),
    ),
}
