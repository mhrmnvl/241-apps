import {
  unwrap,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'
import { financeClient } from '@/shared/api/clients'
import type {
  AdjustBillPayload,
  BulkSppPayload,
  IssueBillPayload,
  ListBillsQuery,
  VoidBillPayload,
} from '../../shared/types'

export const billsApi = {
  list: (query?: ListBillsQuery) =>
    unwrapPage(financeClient.GET('/finance-bills', { params: { query } })),

  getById: (id: string) =>
    unwrap(
      financeClient.GET('/finance-bills/{id}', {
        params: { path: { id } },
      }),
    ),

  issue: (body: IssueBillPayload) =>
    unwrap(financeClient.POST('/finance-bills', { body })),

  bulkSpp: (body: BulkSppPayload) =>
    unwrap(financeClient.POST('/finance-bills/bulk-spp', { body })),

  adjust: (id: string, body: AdjustBillPayload) =>
    unwrap(
      financeClient.POST('/finance-bills/{id}/adjust', {
        params: { path: { id } },
        body,
      }),
    ),

  void: (id: string, body: VoidBillPayload) =>
    unwrap(
      financeClient.POST('/finance-bills/{id}/void', {
        params: { path: { id } },
        body,
      }),
    ),
}
