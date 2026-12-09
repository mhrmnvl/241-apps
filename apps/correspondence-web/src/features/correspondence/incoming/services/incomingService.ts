import { outgoingService } from '@/features/correspondence/outgoing/services/outgoingService'
import { incomingApi } from '../api/incomingApi'
import type {
  CreateDispositionPayload,
  CreateIncomingLetterPayload,
  DispositionResponse,
  DispositionStatus,
  DispositionStatusFilter,
  EmployeeLookupItem,
  IncomingLetter,
  IncomingLetterDisposition,
  IncomingLetterPaginationMeta,
  IncomingLetterSortField,
  IncomingLetterUrgency,
  ListIncomingLettersQuery,
  LookupListResult,
  SaveIncomingLetterResult,
  UpdateDispositionPayload,
  UpdateIncomingLetterPayload,
} from '../types'

export type {
  CreateDispositionPayload,
  CreateIncomingLetterPayload,
  DispositionResponse,
  DispositionStatus,
  DispositionStatusFilter,
  EmployeeLookupItem,
  IncomingLetter,
  IncomingLetterDisposition,
  IncomingLetterPaginationMeta,
  IncomingLetterSortField,
  IncomingLetterUrgency,
  ListIncomingLettersQuery,
  LookupListResult,
  SaveIncomingLetterResult,
  UpdateDispositionPayload,
  UpdateIncomingLetterPayload,
}

export const incomingService = {
  list: (query?: ListIncomingLettersQuery) => incomingApi.list(query),

  getById: (id: string): Promise<IncomingLetter> => incomingApi.getById(id),

  create: (payload: CreateIncomingLetterPayload): Promise<IncomingLetter> =>
    incomingApi.create(payload),

  update: (
    id: string,
    payload: UpdateIncomingLetterPayload,
  ): Promise<IncomingLetter> => incomingApi.update(id, payload),

  remove: (id: string): Promise<void> => incomingApi.remove(id),

  uploadFile: (id: string, file: File): Promise<IncomingLetter> =>
    incomingApi.uploadFile(id, file),

  downloadFile: (id: string): Promise<Blob> => incomingApi.downloadFile(id),

  createDisposition: (
    incomingLetterId: string,
    payload: CreateDispositionPayload,
  ): Promise<DispositionResponse> =>
    incomingApi.createDisposition(incomingLetterId, payload),

  updateDisposition: (
    id: string,
    payload: UpdateDispositionPayload,
  ): Promise<DispositionResponse> => incomingApi.updateDisposition(id, payload),

  removeDisposition: (id: string): Promise<void> =>
    incomingApi.removeDisposition(id),

  searchEmployees: (query?: {
    search?: string
    limit?: number
  }): Promise<LookupListResult<EmployeeLookupItem>> =>
    outgoingService.searchEmployees(query),
}
