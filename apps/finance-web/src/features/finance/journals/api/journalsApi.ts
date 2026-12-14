import {
  unwrap,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'
import { financeClient } from '@/shared/api/clients'
import type {
  ListJournalsQuery,
  PostManualJournalPayload,
  ReverseJournalPayload,
} from '../../shared/types'

export const journalsApi = {
  list: (query?: ListJournalsQuery) =>
    unwrapPage(financeClient.GET('/finance-journals', { params: { query } })),

  getById: (id: string) =>
    unwrap(
      financeClient.GET('/finance-journals/{id}', {
        params: { path: { id } },
      }),
    ),

  postManual: (body: PostManualJournalPayload) =>
    unwrap(financeClient.POST('/finance-journals', { body })),

  reverse: (id: string, body: ReverseJournalPayload) =>
    unwrap(
      financeClient.POST('/finance-journals/{id}/reverse', {
        params: { path: { id } },
        body,
      }),
    ),
}
