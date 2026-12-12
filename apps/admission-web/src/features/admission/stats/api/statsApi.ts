import { admissionClient, unwrap } from '@/shared/api/clients'
import type { AdmissionStatsDto, StatsQueryParams } from '../types'

export async function getAdmissionStats(
  params: StatsQueryParams = {},
): Promise<AdmissionStatsDto> {
  return unwrap(
    admissionClient.GET('/admissions/stats', {
      params: { query: params },
    }),
  )
}
