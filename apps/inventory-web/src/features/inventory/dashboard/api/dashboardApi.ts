import {
  unwrap,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'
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
  async countPendingApprovals(): Promise<number> {
    const { meta } = await unwrapPage<PendingApproval>(
      inventoryClient.GET('/inventory/approvals', {
        params: { query: { limit: 1 } },
      }),
    )
    return meta.total
  },
}
