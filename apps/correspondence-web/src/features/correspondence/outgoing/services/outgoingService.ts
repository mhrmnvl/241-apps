import { outgoingApi } from '../api/outgoingApi'
import type {
  CreateOutgoingLetterPayload,
  EmployeeLookupItem,
  LetterPrintAssetUrls,
  LetterPrintLetterhead,
  LetterPrintSigner,
  LetterheadSnapshot,
  ListOutgoingLettersQuery,
  LookupContext,
  LookupListResult,
  OutgoingLetter,
  OutgoingLetterMode,
  OutgoingLetterPaginationMeta,
  OutgoingLetterSortField,
  OutgoingLetterStatus,
  ReserveOutgoingLetterPayload,
  SignerSnapshot,
  SnapshotAssetSlot,
  StudentLookupItem,
  UpdateOutgoingLetterPayload,
  VoidOutgoingLetterPayload,
} from '../types'

export type {
  CreateOutgoingLetterPayload,
  EmployeeLookupItem,
  LetterPrintAssetUrls,
  LetterPrintLetterhead,
  LetterPrintSigner,
  LetterheadSnapshot,
  ListOutgoingLettersQuery,
  LookupContext,
  LookupListResult,
  OutgoingLetter,
  OutgoingLetterMode,
  OutgoingLetterPaginationMeta,
  OutgoingLetterSortField,
  OutgoingLetterStatus,
  ReserveOutgoingLetterPayload,
  SignerSnapshot,
  SnapshotAssetSlot,
  StudentLookupItem,
  UpdateOutgoingLetterPayload,
  VoidOutgoingLetterPayload,
}

export const outgoingService = {
  list: (query?: ListOutgoingLettersQuery) => outgoingApi.list(query),

  getById: (id: string): Promise<OutgoingLetter> => outgoingApi.getById(id),

  create: (payload: CreateOutgoingLetterPayload): Promise<OutgoingLetter> =>
    outgoingApi.create(payload),

  reserve: (payload: ReserveOutgoingLetterPayload): Promise<OutgoingLetter> =>
    outgoingApi.reserve(payload),

  update: (
    id: string,
    payload: UpdateOutgoingLetterPayload,
  ): Promise<OutgoingLetter> => outgoingApi.update(id, payload),

  issue: (id: string): Promise<OutgoingLetter> => outgoingApi.issue(id),

  voidLetter: (
    id: string,
    payload: VoidOutgoingLetterPayload,
  ): Promise<OutgoingLetter> => outgoingApi.voidLetter(id, payload),

  duplicate: (id: string): Promise<OutgoingLetter> => outgoingApi.duplicate(id),

  remove: (id: string): Promise<void> => outgoingApi.remove(id),

  uploadArchiveFile: (id: string, file: File): Promise<OutgoingLetter> =>
    outgoingApi.uploadArchiveFile(id, file),

  downloadArchiveFile: (id: string): Promise<Blob> =>
    outgoingApi.downloadArchiveFile(id),

  downloadSnapshotAssetOrNull: async (
    id: string,
    slot: SnapshotAssetSlot,
    hasAssetKey: boolean,
  ): Promise<Blob | null> => {
    if (!hasAssetKey) return null
    try {
      return await outgoingApi.downloadSnapshotAsset(id, slot)
    } catch {
      return null
    }
  },

  getContext: (): Promise<LookupContext> => outgoingApi.getContext(),

  searchStudents: (query?: {
    search?: string
    limit?: number
  }): Promise<LookupListResult<StudentLookupItem>> =>
    outgoingApi.searchStudents(query),

  searchEmployees: (query?: {
    search?: string
    limit?: number
  }): Promise<LookupListResult<EmployeeLookupItem>> =>
    outgoingApi.searchEmployees(query),
}
