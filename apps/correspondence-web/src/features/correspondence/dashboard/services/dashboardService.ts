import { settingsService } from '@/features/correspondence/settings/services/settingsService'
import { dashboardApi } from '../api/dashboardApi'
import type { DashboardSummary, LookupContext } from '../types'

export type { DashboardSummary, LookupContext }

export const dashboardService = {
  getSummary: (year?: number): Promise<DashboardSummary> =>
    dashboardApi.getSummary(year),

  getContext: (): Promise<LookupContext> => dashboardApi.getContext(),

  getLogoPreviewBlob: async (): Promise<Blob | null> => {
    try {
      const setting = await settingsService.getSetting()
      return await settingsService.downloadAssetOrNull(
        'logo',
        Boolean(setting.logoStorageKey),
      )
    } catch {
      return null
    }
  },
}
