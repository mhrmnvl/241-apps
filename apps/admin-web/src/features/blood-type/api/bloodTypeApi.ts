import type { PaginatedReferenceQuery } from '@/features/reference-data'
import { identityClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  BloodTypeItem,
  CreateBloodTypePayload,
  UpdateBloodTypePayload,
} from '../types'

export const bloodTypeApi = {
  list: (query?: PaginatedReferenceQuery) =>
    unwrapPage<BloodTypeItem>(
      identityClient.GET('/blood-types', { params: { query } }),
    ),

  create: (body: CreateBloodTypePayload) =>
    unwrap<BloodTypeItem>(identityClient.POST('/blood-types', { body })),

  update: (id: string, body: UpdateBloodTypePayload) =>
    unwrap<BloodTypeItem>(
      identityClient.PATCH('/blood-types/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string) =>
    unwrap<void>(
      identityClient.DELETE('/blood-types/{id}', {
        params: { path: { id } },
      }),
    ),
}
