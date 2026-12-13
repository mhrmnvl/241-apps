import {
  unwrap,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'
import { financeClient } from '@/shared/api/clients'
import type {
  CreateCashierDepositPayload,
  ListCashierDepositsQuery,
  ListUnremittedPaymentsQuery,
  RejectCashierDepositPayload,
  UpdateCashierDepositPayload,
} from '../../shared/types'

export const depositsApi = {
  listUnremitted: (query?: ListUnremittedPaymentsQuery) =>
    unwrap(
      financeClient.GET('/finance-payments/deposits/unremitted', {
        params: { query },
      }),
    ),

  list: (query?: ListCashierDepositsQuery) =>
    unwrapPage(
      financeClient.GET('/finance-payments/deposits', { params: { query } }),
    ),

  getById: (id: string) =>
    unwrap(
      financeClient.GET('/finance-payments/deposits/{id}', {
        params: { path: { id } },
      }),
    ),

  create: (body: CreateCashierDepositPayload) =>
    unwrap(financeClient.POST('/finance-payments/deposits', { body })),

  update: (id: string, body: UpdateCashierDepositPayload) =>
    unwrap(
      financeClient.PATCH('/finance-payments/deposits/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  submit: (id: string) =>
    unwrap(
      financeClient.POST('/finance-payments/deposits/{id}/submit', {
        params: { path: { id } },
      }),
    ),

  receive: (id: string) =>
    unwrap(
      financeClient.POST('/finance-payments/deposits/{id}/receive', {
        params: { path: { id } },
      }),
    ),

  reject: (id: string, body: RejectCashierDepositPayload) =>
    unwrap(
      financeClient.POST('/finance-payments/deposits/{id}/reject', {
        params: { path: { id } },
        body,
      }),
    ),
}
