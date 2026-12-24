import { counselingClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  CreateActivityInput,
  ListActivitiesQuery,
  UpdateActivityInput,
  UploadActivityDocumentInput,
} from '../types'

export const activitiesApi = {
  list: (query?: ListActivitiesQuery) =>
    unwrapPage(
      counselingClient.GET('/counseling-activities', {
        params: { query },
      }),
    ),

  getById: (id: string) =>
    unwrap(
      counselingClient.GET('/counseling-activities/{id}', {
        params: { path: { id } },
      }),
    ),

  create: (body: CreateActivityInput) =>
    unwrap(
      counselingClient.POST('/counseling-activities', {
        body,
      }),
    ),

  update: (id: string, body: UpdateActivityInput) =>
    unwrap(
      counselingClient.PATCH('/counseling-activities/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string) =>
    unwrap<void>(
      counselingClient.DELETE('/counseling-activities/{id}', {
        params: { path: { id } },
      }),
    ),

  uploadDocument: (id: string, input: UploadActivityDocumentInput) => {
    const form = new FormData()
    form.append('file', input.file)
    form.append('docType', input.docType)
    const title = input.title.trim()
    form.append('title', title)
    const notes = input.notes?.trim()
    if (notes) {
      form.append('notes', notes)
    }
    if (input.sortOrder !== undefined) {
      form.append('sortOrder', String(input.sortOrder))
    }
    return unwrap(
      counselingClient.POST('/counseling-activities/{id}/documents', {
        params: { path: { id } },
        body: {
          file: input.file.name,
          docType: input.docType,
          title,
          notes: notes || null,
          sortOrder: input.sortOrder ?? null,
        },
        bodySerializer: () => form,
      }),
    )
  },

  deleteDocument: (id: string, docId: string) =>
    unwrap<void>(
      counselingClient.DELETE('/counseling-activities/{id}/documents/{docId}', {
        params: { path: { id, docId } },
      }),
    ),
}
