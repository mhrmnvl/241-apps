import { correspondenceClient, unwrap } from '@/shared/api/clients'

export const dashboardApi = {
  getSummary: (year?: number) =>
    unwrap(
      correspondenceClient.GET('/correspondence/dashboard', {
        params: { query: year !== undefined ? { year } : undefined },
      }),
    ),

  getContext: () =>
    unwrap(correspondenceClient.GET('/correspondence/lookups/context')),
}
