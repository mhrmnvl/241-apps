import { counselingClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  CreateIncidentInput,
  ListIncidentsQuery,
  UpdateIncidentInput,
  UploadEvidenceInput,
} from '../types'

export const incidentsApi = {
  list: (query?: ListIncidentsQuery) =>
    unwrapPage(
      counselingClient.GET('/counseling-incidents', {
        params: { query },
      }),
    ),

  getById: (id: string) =>
    unwrap(
      counselingClient.GET('/counseling-incidents/{id}', {
        params: { path: { id } },
      }),
    ),

  create: (body: CreateIncidentInput) =>
    unwrap(
      counselingClient.POST('/counseling-incidents', {
        body,
      }),
    ),

  update: (id: string, body: UpdateIncidentInput) =>
    unwrap(
      counselingClient.PATCH('/counseling-incidents/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string) =>
    unwrap<void>(
      counselingClient.DELETE('/counseling-incidents/{id}', {
        params: { path: { id } },
      }),
    ),

  uploadEvidence: (id: string, input: UploadEvidenceInput) => {
    const form = new FormData()
    form.append('file', input.file)
    const caption = input.caption?.trim()
    if (caption) {
      form.append('caption', caption)
    }
    if (input.sortOrder !== undefined) {
      form.append('sortOrder', String(input.sortOrder))
    }
    return unwrap(
      counselingClient.POST('/counseling-incidents/{id}/evidences', {
        params: { path: { id } },
        body: {
          file: input.file.name,
          caption: caption || null,
          sortOrder: input.sortOrder ?? null,
        },
        bodySerializer: () => form,
      }),
    )
  },

  deleteEvidence: (id: string, evidenceId: string) =>
    unwrap<void>(
      counselingClient.DELETE(
        '/counseling-incidents/{id}/evidences/{evidenceId}',
        {
          params: { path: { id, evidenceId } },
        },
      ),
    ),
}
