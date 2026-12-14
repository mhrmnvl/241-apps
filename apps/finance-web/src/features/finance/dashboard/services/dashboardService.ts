import type { DashboardQuery, DashboardResponse } from '../../shared/types'
import { dashboardApi } from '../api/dashboardApi'

export const dashboardService = {
  getDashboard: (query?: DashboardQuery): Promise<DashboardResponse> =>
    dashboardApi.getDashboard(query),
}
