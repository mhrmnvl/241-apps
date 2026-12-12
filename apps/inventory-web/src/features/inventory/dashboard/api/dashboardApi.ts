import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { inventoryClient } from '@/shared/api/clients'
import type {
  AssetDashboardSummary,
  LoanDashboardSummary,
  PendingApproval,
} from '../types'

export const dashboardApi = {
  getAssetSummary(): Promise<AssetDashboardSummary> {
    return unwrap(inventoryClient.GET('/inventory/dashboard/assets'))
  },
  getLoanSummary(): Promise<LoanDashboardSummary> {
    return unwrap(inventoryClient.GET('/inventory/dashboard/loans'))
  },
  getPendingApprovals(): Promise<PendingApproval[]> {
    return unwrap(inventoryClient.GET('/inventory/approvals'))
  },
}
