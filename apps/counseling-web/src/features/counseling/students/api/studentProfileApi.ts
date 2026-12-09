import { counselingClient, unwrap } from '@/shared/api/clients'

export const studentProfileApi = {
  getProfile: (studentId: string, semesterId?: string) =>
    unwrap(
      counselingClient.GET('/counseling-students/{studentId}/profile', {
        params: {
          path: { studentId },
          query: semesterId ? { semesterId } : undefined,
        },
      }),
    ),
}
