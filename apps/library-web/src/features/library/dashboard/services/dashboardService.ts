import { dashboardApi } from '../api/dashboardApi'

export const dashboardService = {
  getSummary: () => dashboardApi.getSummary(),
}
