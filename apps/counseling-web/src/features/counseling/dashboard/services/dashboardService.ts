import { dashboardApi } from '../api/dashboardApi'

export const dashboardService = {
  getSummary: (semesterId?: string) => dashboardApi.getSummary(semesterId),
}
