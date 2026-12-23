import { uploadFormData } from '@mts241alikhlash/web-shared/utils/upload-form-data'
import type { PaginationMeta } from '@mts241alikhlash/web-shared/types/api'
import {
  correspondenceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@/shared/api/clients'
import type {
  CreateOutgoingLetterPayload,
  EmployeeLookupItem,
  ListOutgoingLettersQuery,
  LookupListResult,
  LookupMeta,
  OutgoingLetter,
  OutgoingLetterPaginationMeta,
  ReserveOutgoingLetterPayload,
  SnapshotAssetSlot,
  StudentLookupItem,
  UpdateOutgoingLetterPayload,
  VoidOutgoingLetterPayload,
} from '../types'

export const outgoingApi = {
  list: (query?: ListOutgoingLettersQuery) =>
    unwrapPage<OutgoingLetter, OutgoingLetterPaginationMeta>(
      correspondenceClient.GET('/correspondence/outgoing-letters', {
        params: { query },
      }),
    ),

  getById: (id: string) =>
    unwrap(
      correspondenceClient.GET('/correspondence/outgoing-letters/{id}', {
        params: { path: { id } },
      }),
    ),

  create: (body: CreateOutgoingLetterPayload) =>
    unwrap(
      correspondenceClient.POST('/correspondence/outgoing-letters', { body }),
    ),

  reserve: (body: ReserveOutgoingLetterPayload) =>
    unwrap(
      correspondenceClient.POST('/correspondence/outgoing-letters/reserve', {
        body,
      }),
    ),

  update: (id: string, body: UpdateOutgoingLetterPayload) =>
    unwrap(
      correspondenceClient.PATCH('/correspondence/outgoing-letters/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  issue: (id: string) =>
    unwrap(
      correspondenceClient.POST('/correspondence/outgoing-letters/{id}/issue', {
        params: { path: { id } },
      }),
    ),

  voidLetter: (id: string, body: VoidOutgoingLetterPayload) =>
    unwrap(
      correspondenceClient.POST('/correspondence/outgoing-letters/{id}/void', {
        params: { path: { id } },
        body,
      }),
    ),

  duplicate: (id: string) =>
    unwrap(
      correspondenceClient.POST(
        '/correspondence/outgoing-letters/{id}/duplicate',
        {
          params: { path: { id } },
        },
      ),
    ),

  remove: (id: string) =>
    unwrap<void>(
      correspondenceClient.DELETE('/correspondence/outgoing-letters/{id}', {
        params: { path: { id } },
      }),
    ),

  uploadArchiveFile: (id: string, file: File) =>
    unwrap(
      correspondenceClient.POST(
        '/correspondence/outgoing-letters/{id}/archive-file',
        {
          params: { path: { id } },
          ...uploadFormData(file),
        },
      ),
    ),

  downloadArchiveFile: (id: string) =>
    unwrapBlob(
      correspondenceClient.GET(
        '/correspondence/outgoing-letters/{id}/archive-file',
        {
          params: { path: { id } },
          parseAs: 'blob',
        },
      ),
    ),

  downloadSnapshotAsset: (id: string, slot: SnapshotAssetSlot) =>
    unwrapBlob(
      correspondenceClient.GET(
        '/correspondence/outgoing-letters/{id}/snapshot-asset/{slot}',
        {
          params: { path: { id, slot } },
          parseAs: 'blob',
        },
      ),
    ),

  getContext: () =>
    unwrap(correspondenceClient.GET('/correspondence/lookups/context')),

  searchStudents: async (query?: {
    search?: string
    limit?: number
  }): Promise<LookupListResult<StudentLookupItem>> => {
    const result = await unwrapPage<
      StudentLookupItem,
      LookupMeta & Partial<PaginationMeta>
    >(
      correspondenceClient.GET('/correspondence/lookups/students', {
        params: { query },
      }),
    )
    return {
      items: result.data,
      degraded: Boolean(result.meta.degraded),
    }
  },

  searchEmployees: async (query?: {
    search?: string
    limit?: number
  }): Promise<LookupListResult<EmployeeLookupItem>> => {
    const result = await unwrapPage<
      EmployeeLookupItem,
      LookupMeta & Partial<PaginationMeta>
    >(
      correspondenceClient.GET('/correspondence/lookups/employees', {
        params: { query },
      }),
    )
    return {
      items: result.data,
      degraded: Boolean(result.meta.degraded),
    }
  },
}
