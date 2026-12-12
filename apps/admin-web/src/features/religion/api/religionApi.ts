import type { PaginatedReferenceQuery } from '@/features/reference-data'
import { identityClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  CreateReligionPayload,
  ReligionItem,
  UpdateReligionPayload,
} from '../types'

export const religionApi = {
  list: (query?: PaginatedReferenceQuery) =>
    unwrapPage<ReligionItem>(
      identityClient.GET('/religions', { params: { query } }),
    ),

  create: (body: CreateReligionPayload) =>
    unwrap<ReligionItem>(identityClient.POST('/religions', { body })),

  update: (id: string, body: UpdateReligionPayload) =>
    unwrap<ReligionItem>(
      identityClient.PATCH('/religions/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string) =>
    unwrap<void>(
      identityClient.DELETE('/religions/{id}', {
        params: { path: { id } },
      }),
    ),
}
