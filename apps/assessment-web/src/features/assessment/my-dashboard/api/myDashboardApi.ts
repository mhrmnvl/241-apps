import { assessmentClient, unwrap } from '@/shared/api/clients'
import type { InstitutionDashboard, MyDashboard } from '../types'

export const myDashboardApi = {
  getMyDashboard: (): Promise<MyDashboard> =>
    unwrap(assessmentClient.GET('/dashboards/me')),
  getInstitutionDashboard: (): Promise<InstitutionDashboard> =>
    unwrap(assessmentClient.GET('/dashboards/institution')),
}
