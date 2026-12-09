import type { components } from '@mts241alikhlash/correspondence-api'

export type MyDisposition = components['schemas']['MyDisposition']
export type MyDispositionIncomingLetter =
  components['schemas']['MyDispositionIncomingLetter']
export type MyDispositionPaginationMeta =
  components['schemas']['PaginationMeta']
export type UpdateMyDispositionPayload =
  components['schemas']['UpdateMyDispositionInput']
export type DispositionStatus = components['schemas']['DispositionStatus']
export type IncomingLetterUrgency =
  components['schemas']['IncomingLetterUrgency']

export interface ListMyDispositionsQuery {
  page?: number
  limit?: number
  status?: DispositionStatus
  search?: string
}
