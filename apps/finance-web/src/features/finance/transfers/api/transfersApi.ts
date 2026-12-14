import {
  unwrap,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'
import { financeClient } from '@/shared/api/clients'
import type {
  CreateCashTransferPayload,
  CreateFundTransferPayload,
  ListTransfersQuery,
  VoidTransferPayload,
} from '../../shared/types'

export const transfersApi = {
  listCashTransfers: (query?: ListTransfersQuery) =>
    unwrapPage(
      financeClient.GET('/finance-cash-transfers', { params: { query } }),
    ),

  createCashTransfer: (body: CreateCashTransferPayload) =>
    unwrap(financeClient.POST('/finance-cash-transfers', { body })),

  voidCashTransfer: (id: string, body: VoidTransferPayload) =>
    unwrap(
      financeClient.POST('/finance-cash-transfers/{id}/void', {
        params: { path: { id } },
        body,
      }),
    ),

  listFundTransfers: (query?: ListTransfersQuery) =>
    unwrapPage(
      financeClient.GET('/finance-fund-transfers', { params: { query } }),
    ),

  createFundTransfer: (body: CreateFundTransferPayload) =>
    unwrap(financeClient.POST('/finance-fund-transfers', { body })),

  voidFundTransfer: (id: string, body: VoidTransferPayload) =>
    unwrap(
      financeClient.POST('/finance-fund-transfers/{id}/void', {
        params: { path: { id } },
        body,
      }),
    ),
}
