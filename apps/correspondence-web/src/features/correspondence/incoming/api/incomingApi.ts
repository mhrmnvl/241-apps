import { uploadFormData } from '@mts241alikhlash/web-shared/utils/upload-form-data'
import {
  correspondenceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@/shared/api/clients'
import type {
  CreateDispositionPayload,
  CreateIncomingLetterPayload,
  IncomingLetter,
  IncomingLetterPaginationMeta,
  ListIncomingLettersQuery,
  UpdateDispositionPayload,
  UpdateIncomingLetterPayload,
} from '../types'

export const incomingApi = {
  list: (query?: ListIncomingLettersQuery) =>
    unwrapPage<IncomingLetter, IncomingLetterPaginationMeta>(
      correspondenceClient.GET('/correspondence/incoming-letters', {
        params: { query },
      }),
    ),

  getById: (id: string) =>
    unwrap(
      correspondenceClient.GET('/correspondence/incoming-letters/{id}', {
        params: { path: { id } },
      }),
    ),

  create: (body: CreateIncomingLetterPayload) =>
    unwrap(
      correspondenceClient.POST('/correspondence/incoming-letters', { body }),
    ),

  update: (id: string, body: UpdateIncomingLetterPayload) =>
    unwrap(
      correspondenceClient.PATCH('/correspondence/incoming-letters/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string) =>
    unwrap<void>(
      correspondenceClient.DELETE('/correspondence/incoming-letters/{id}', {
        params: { path: { id } },
      }),
    ),

  uploadFile: (id: string, file: File) =>
    unwrap(
      correspondenceClient.POST('/correspondence/incoming-letters/{id}/file', {
        params: { path: { id } },
        ...uploadFormData(file),
      }),
    ),

  downloadFile: (id: string) =>
    unwrapBlob(
      correspondenceClient.GET('/correspondence/incoming-letters/{id}/file', {
        params: { path: { id } },
        parseAs: 'blob',
      }),
    ),

  createDisposition: (
    incomingLetterId: string,
    body: CreateDispositionPayload,
  ) =>
    unwrap(
      correspondenceClient.POST(
        '/correspondence/incoming-letters/{id}/dispositions',
        {
          params: { path: { id: incomingLetterId } },
          body,
        },
      ),
    ),

  updateDisposition: (id: string, body: UpdateDispositionPayload) =>
    unwrap(
      correspondenceClient.PATCH('/correspondence/dispositions/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  removeDisposition: (id: string) =>
    unwrap<void>(
      correspondenceClient.DELETE('/correspondence/dispositions/{id}', {
        params: { path: { id } },
      }),
    ),
}
