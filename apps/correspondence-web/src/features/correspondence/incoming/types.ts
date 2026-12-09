import type { components } from '@mts241alikhlash/correspondence-api'
import type {
  EmployeeLookupItem,
  LookupListResult,
} from '@/features/correspondence/outgoing/types'

export type { EmployeeLookupItem, LookupListResult }

export type IncomingLetter = components['schemas']['IncomingLetter']
export type IncomingLetterPaginationMeta =
  components['schemas']['PaginationMeta']
export type IncomingLetterDisposition = components['schemas']['DispositionDto']
export type DispositionResponse = components['schemas']['DispositionDto']
export type CreateIncomingLetterPayload =
  components['schemas']['CreateIncomingLetterInput']
export type UpdateIncomingLetterPayload =
  components['schemas']['UpdateIncomingLetterInput']
export type CreateDispositionPayload =
  components['schemas']['CreateDispositionInput']
export type UpdateDispositionPayload =
  components['schemas']['UpdateDispositionInput']

export type IncomingLetterUrgency =
  components['schemas']['IncomingLetterUrgency']
export type DispositionStatus = components['schemas']['DispositionStatus']
export type DispositionStatusFilter =
  components['schemas']['IncomingDispositionStatusFilter']
export type IncomingLetterSortField =
  components['schemas']['IncomingLetterSortBy']

export interface ListIncomingLettersQuery {
  page?: number
  limit?: number
  year?: number
  urgency?: IncomingLetterUrgency
  dispositionStatus?: DispositionStatusFilter
  search?: string
  sortBy?: IncomingLetterSortField
  sortOrder?: 'asc' | 'desc'
}

export interface SaveIncomingLetterResult {
  letter: IncomingLetter
  uploadError: Error | null
}
