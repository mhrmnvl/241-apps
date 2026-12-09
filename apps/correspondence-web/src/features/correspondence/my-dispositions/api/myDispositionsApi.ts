import {
  correspondenceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@/shared/api/clients'
import type {
  ListMyDispositionsQuery,
  MyDisposition,
  MyDispositionPaginationMeta,
  UpdateMyDispositionPayload,
} from '../types'

export const myDispositionsApi = {
  list: (query?: ListMyDispositionsQuery) =>
    unwrapPage<MyDisposition, MyDispositionPaginationMeta>(
      correspondenceClient.GET('/correspondence/me/dispositions', {
        params: { query },
      }),
    ),

  getById: (id: string) =>
    unwrap(
      correspondenceClient.GET('/correspondence/me/dispositions/{id}', {
        params: { path: { id } },
      }),
    ),

  update: (id: string, body: UpdateMyDispositionPayload) =>
    unwrap(
      correspondenceClient.PATCH('/correspondence/me/dispositions/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  downloadIncomingFile: (id: string) =>
    unwrapBlob(
      correspondenceClient.GET(
        '/correspondence/me/dispositions/{id}/incoming-file',
        {
          params: { path: { id } },
          parseAs: 'blob',
        },
      ),
    ),
}
