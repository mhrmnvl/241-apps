import type { components } from '@mts241alikhlash/admission-api'

export type AdmissionStatsDto = components['schemas']['AdmissionStatsDto']
export type WaveStatsDto = components['schemas']['WaveStatsDto']

export interface StatsQueryParams {
  academicYearId?: string
  waveId?: string
}
