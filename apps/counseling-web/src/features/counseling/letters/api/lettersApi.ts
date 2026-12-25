import { counselingClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type { operations } from '@mts241alikhlash/counseling-api'
import type {
  CreateLetterInput,
  LinkEvidenceInput,
  ListLettersQuery,
  UpdateLetterAttachmentInput,
  UpdateLetterInput,
  UploadLetterAttachmentInput,
  VoidLetterInput,
} from '../types'

type ListActivitiesQuery =
  operations['handle_list_activities']['parameters']['query']

export const lettersApi = {
  list: (query?: ListLettersQuery) =>
    unwrapPage(
      counselingClient.GET('/counseling-letters', {
        params: { query },
      }),
    ),

  getById: (id: string) =>
    unwrap(
      counselingClient.GET('/counseling-letters/{id}', {
        params: { path: { id } },
      }),
    ),

  create: (body: CreateLetterInput) =>
    unwrap(
      counselingClient.POST('/counseling-letters', {
        body,
      }),
    ),

  update: (id: string, body: UpdateLetterInput) =>
    unwrap(
      counselingClient.PATCH('/counseling-letters/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string) =>
    unwrap<void>(
      counselingClient.DELETE('/counseling-letters/{id}', {
        params: { path: { id } },
      }),
    ),

  issue: (id: string) =>
    unwrap(
      counselingClient.POST('/counseling-letters/{id}/issue', {
        params: { path: { id } },
      }),
    ),

  voidLetter: (id: string, body: VoidLetterInput) =>
    unwrap(
      counselingClient.POST('/counseling-letters/{id}/void', {
        params: { path: { id } },
        body,
      }),
    ),

  uploadSignedArchive: (id: string, file: File) => {
    const form = new FormData()
    form.append('file', file)
    return unwrap(
      counselingClient.POST('/counseling-letters/{id}/signed-archive', {
        params: { path: { id } },
        body: { file: file.name },
        bodySerializer: () => form,
      }),
    )
  },

  linkEvidence: (id: string, body: LinkEvidenceInput) =>
    unwrap(
      counselingClient.POST(
        '/counseling-letters/{id}/attachments/link-evidence',
        {
          params: { path: { id } },
          body,
        },
      ),
    ),

  uploadAttachment: (id: string, input: UploadLetterAttachmentInput) => {
    const form = new FormData()
    form.append('file', input.file)
    const label = input.label?.trim()
    if (label) {
      form.append('label', label)
    }
    if (input.includeInPrint !== undefined) {
      form.append('includeInPrint', String(input.includeInPrint))
    }
    if (input.sortOrder !== undefined) {
      form.append('sortOrder', String(input.sortOrder))
    }
    return unwrap(
      counselingClient.POST('/counseling-letters/{id}/attachments/upload', {
        params: { path: { id } },
        body: {
          file: input.file.name,
          label: label || null,
          includeInPrint: input.includeInPrint ?? null,
          sortOrder: input.sortOrder ?? null,
        },
        bodySerializer: () => form,
      }),
    )
  },

  updateAttachment: (
    id: string,
    entryId: string,
    body: UpdateLetterAttachmentInput,
  ) =>
    unwrap(
      counselingClient.PATCH('/counseling-letters/{id}/attachments/{entryId}', {
        params: { path: { id, entryId } },
        body,
      }),
    ),

  deleteAttachment: (id: string, entryId: string) =>
    unwrap<void>(
      counselingClient.DELETE(
        '/counseling-letters/{id}/attachments/{entryId}',
        {
          params: { path: { id, entryId } },
        },
      ),
    ),

  listActivities: (query?: ListActivitiesQuery) =>
    unwrapPage(
      counselingClient.GET('/counseling-activities', {
        params: { query },
      }),
    ),

  getActivityById: (id: string) =>
    unwrap(
      counselingClient.GET('/counseling-activities/{id}', {
        params: { path: { id } },
      }),
    ),
}
