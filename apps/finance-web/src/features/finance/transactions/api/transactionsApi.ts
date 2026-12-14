import {
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'
import { financeClient, uploadProofFormData } from '@/shared/api/clients'
import type {
  ApproveCashTransactionPayload,
  CreateCashTransactionPayload,
  ListCashTransactionsQuery,
  RejectCashTransactionPayload,
  UpdateCashTransactionPayload,
  VoidCashTransactionPayload,
} from '../../shared/types'

export const transactionsApi = {
  list: (query?: ListCashTransactionsQuery) =>
    unwrapPage(
      financeClient.GET('/finance-transactions', { params: { query } }),
    ),

  getById: (id: string) =>
    unwrap(
      financeClient.GET('/finance-transactions/{id}', {
        params: { path: { id } },
      }),
    ),

  create: (body: CreateCashTransactionPayload) =>
    unwrap(financeClient.POST('/finance-transactions', { body })),

  update: (id: string, body: UpdateCashTransactionPayload) =>
    unwrap(
      financeClient.PATCH('/finance-transactions/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  submit: (id: string) =>
    unwrap(
      financeClient.POST('/finance-transactions/{id}/submit', {
        params: { path: { id } },
      }),
    ),

  approve: (id: string, body?: ApproveCashTransactionPayload) =>
    unwrap(
      financeClient.POST('/finance-transactions/{id}/approve', {
        params: { path: { id } },
        body: body ?? { confirmOverBudget: false },
      }),
    ),

  reject: (id: string, body: RejectCashTransactionPayload) =>
    unwrap(
      financeClient.POST('/finance-transactions/{id}/reject', {
        params: { path: { id } },
        body,
      }),
    ),

  void: (id: string, body: VoidCashTransactionPayload) =>
    unwrap(
      financeClient.POST('/finance-transactions/{id}/void', {
        params: { path: { id } },
        body,
      }),
    ),

  uploadProof: (id: string, file: File) =>
    unwrap(
      financeClient.PUT('/finance-transactions/{id}/proof', {
        params: { path: { id } },
        ...uploadProofFormData(file),
      }),
    ),

  downloadProof: (id: string) =>
    unwrapBlob(
      financeClient.GET('/finance-transactions/{id}/proof', {
        params: { path: { id } },
        parseAs: 'blob',
      }),
    ),
}
