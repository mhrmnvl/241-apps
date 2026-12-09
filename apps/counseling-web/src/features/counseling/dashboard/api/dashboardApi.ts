import { counselingClient, unwrap } from '@/shared/api/clients'

export const dashboardApi = {
  getSummary: (semesterId?: string) =>
    unwrap(
      counselingClient.GET('/counseling-dashboard/summary', {
        params: {
          query: semesterId ? { semesterId } : undefined,
        },
      }),
    ),
}
