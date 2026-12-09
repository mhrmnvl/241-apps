import {
  unwrap,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'
import { libraryClient } from '@/shared/api/clients'
import type { ListFinesQuery, WaiveFineInput } from '../types'

export const finesApi = {
  list: (query?: ListFinesQuery) =>
    unwrapPage(libraryClient.GET('/library/fines', { params: { query } })),

  pay: (id: string) =>
    unwrap(
      libraryClient.POST('/library/fines/{id}/pay', {
        params: { path: { id } },
      }),
    ),

  waive: (id: string, body: WaiveFineInput) =>
    unwrap(
      libraryClient.POST('/library/fines/{id}/waive', {
        params: { path: { id } },
        body,
      }),
    ),
}
