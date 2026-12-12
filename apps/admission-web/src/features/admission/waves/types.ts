import type { components } from '@mts241alikhlash/admission-api'

export type WaveSummaryDto = components['schemas']['WaveSummaryDto']
export type WaveDto = components['schemas']['WaveDto']
export type CreateWaveRequest = components['schemas']['CreateWaveRequest']
export type UpdateWaveRequest = components['schemas']['UpdateWaveRequest']

export interface WaveListQuery {
  academicYearId?: string
  isActive?: boolean
  search?: string
  page?: number
  limit?: number
}

export interface WaveFormPayload {
  code: string
  name: string
  academicYearId: string
  startDate: string
  endDate: string
  quota: number
  registrationFee: number
  description: string | null
  isActive: boolean
}
