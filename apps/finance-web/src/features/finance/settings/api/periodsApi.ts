import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { financeClient } from '@/shared/api/clients'
import type { ReopenPeriodPayload } from '../../shared/types'

export const periodsApi = {
  listPeriods: (year?: number) =>
    unwrap(
      financeClient.GET('/finance-periods', {
        params: { query: year !== undefined ? { year } : undefined },
      }),
    ),

  closePeriod: (year: number, month: number) =>
    unwrap(
      financeClient.POST('/finance-periods/{year}/{month}/close', {
        params: { path: { year, month } },
      }),
    ),

  reopenPeriod: (year: number, month: number, body: ReopenPeriodPayload) =>
    unwrap(
      financeClient.POST('/finance-periods/{year}/{month}/reopen', {
        params: { path: { year, month } },
        body,
      }),
    ),
}
