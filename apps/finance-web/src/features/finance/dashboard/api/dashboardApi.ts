import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { financeClient } from '@/shared/api/clients'
import type { DashboardQuery, DashboardResponse } from '../../shared/types'

export const dashboardApi = {
  getDashboard: (query?: DashboardQuery) =>
    unwrap<DashboardResponse>(
      financeClient.GET('/finance-dashboard', { params: { query } }),
    ),
}
