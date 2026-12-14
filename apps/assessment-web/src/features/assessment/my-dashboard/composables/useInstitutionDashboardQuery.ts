import { useQuery } from '@tanstack/vue-query'
import { myDashboardApi } from '../api/myDashboardApi'
import { dashboardQueryKeys } from '../queryKeys'

export function useInstitutionDashboardQuery() {
  return useQuery({
    queryKey: dashboardQueryKeys.institution(),
    queryFn: () => myDashboardApi.getInstitutionDashboard(),
  })
}
