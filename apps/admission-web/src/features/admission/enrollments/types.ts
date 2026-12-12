import type { components } from '@mts241alikhlash/admission-api'

export type EnrollmentTab = components['schemas']['EnrollmentTab']
export type EnrollmentRowDto = components['schemas']['EnrollmentRowDto']
export type EnrollmentMetaDto = components['schemas']['EnrollmentMetaDto']
export type EnrollmentCountsDto = components['schemas']['EnrollmentCountsDto']
export type EnrollmentYearDto = components['schemas']['EnrollmentYearDto']
export type SetPlacementRequest = components['schemas']['SetPlacementRequest']
export type PlacementDto = components['schemas']['PlacementDto']
export type NisPreviewDto = components['schemas']['NisPreviewDto']
export type NisPreviewRowDto = components['schemas']['NisPreviewRowDto']
export type NisSkippedDto = components['schemas']['NisSkippedDto']
export type ComposeNisRequest = components['schemas']['ComposeNisRequest']
export type NisComposeDto = components['schemas']['NisComposeDto']
export type LockNisRequest = components['schemas']['LockNisRequest']
export type NisLockDto = components['schemas']['NisLockDto']
export type ProcessEnrollmentsRequest =
  components['schemas']['ProcessEnrollmentsRequest']
export type ProcessEnrollmentsDto =
  components['schemas']['ProcessEnrollmentsDto']
export type ProcessNisnInput = components['schemas']['ProcessNisnInput']

export interface EnrollmentQueueQuery {
  tab?: EnrollmentTab
  search?: string
  waveId?: string
  page?: number
  limit?: number
}

export interface ProcessSummary {
  enrolled: number
  problems: { name: string; reason: string }[]
}
