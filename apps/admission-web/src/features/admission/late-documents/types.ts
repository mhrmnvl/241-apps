import type { components } from '@mts241alikhlash/admission-api'

export type LateDocumentStatus = components['schemas']['LateDocumentStatus']
export type LateDocumentStatusFilter =
  components['schemas']['LateDocumentStatusFilter']
export type LateDocumentUrgency = components['schemas']['LateDocumentUrgency']
export type LateDocumentRowDto = components['schemas']['LateDocumentRowDto']
export type LateDocumentMetaDto = components['schemas']['LateDocumentMetaDto']
export type LateDocumentCountsDto =
  components['schemas']['LateDocumentCountsDto']
export type LateDocumentMissingDate =
  components['schemas']['LateDocumentMissingDate']
export type LateDocumentYearDto = components['schemas']['LateDocumentYearDto']
export type DecideLateDocumentRequest =
  components['schemas']['DecideLateDocumentRequest']
export type DecideLateDocumentStatus =
  components['schemas']['DecideLateDocumentStatus']
export type LateDocumentSavedDto = components['schemas']['LateDocumentSavedDto']

export interface LateDocumentQuery {
  status?: LateDocumentStatusFilter
  documentTypeId?: string
  waveId?: string
  search?: string
  page?: number
  limit?: number
}
