import {
  unwrap,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'
import { inventoryClient } from '@/shared/api/clients'
import type {
  CreateLoanInput,
  HistoryListQuery,
  InventoryHistory,
  InventoryLoan,
  LoanListQuery,
  ReturnLoanInput,
} from '../types'

export const circulationApi = {
  listLoans: (query?: LoanListQuery) =>
    unwrapPage<InventoryLoan>(
      inventoryClient.GET('/inventory/loans', {
        params: { query },
      }),
    ),

  createLoan: (body: CreateLoanInput): Promise<InventoryLoan> =>
    unwrap(inventoryClient.POST('/inventory/loans', { body })),

  returnLoan: (id: string, body: ReturnLoanInput): Promise<InventoryLoan> =>
    unwrap(
      inventoryClient.POST('/inventory/loans/{id}/return', {
        params: { path: { id } },
        body,
      }),
    ),

  cancelLoan: (id: string): Promise<InventoryLoan> =>
    unwrap(
      inventoryClient.POST('/inventory/loans/{id}/cancel', {
        params: { path: { id } },
      }),
    ),

  listHistories: (query?: HistoryListQuery) =>
    unwrapPage<InventoryHistory>(
      inventoryClient.GET('/inventory/histories', {
        params: { query },
      }),
    ),
}
