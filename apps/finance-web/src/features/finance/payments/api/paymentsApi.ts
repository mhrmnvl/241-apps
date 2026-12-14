import {
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'
import { financeClient, uploadProofFormData } from '@/shared/api/clients'
import type {
  CreatePaymentPayload,
  ListPaymentsQuery,
  VoidPaymentPayload,
} from '../../shared/types'

export const paymentsApi = {
  list: (query?: ListPaymentsQuery) =>
    unwrapPage(financeClient.GET('/finance-payments', { params: { query } })),

  getById: (id: string) =>
    unwrap(
      financeClient.GET('/finance-payments/{id}', {
        params: { path: { id } },
      }),
    ),

  getReceipt: (id: string) =>
    unwrap(
      financeClient.GET('/finance-payments/{id}/receipt', {
        params: { path: { id } },
      }),
    ),

  create: (body: CreatePaymentPayload) =>
    unwrap(financeClient.POST('/finance-payments', { body })),

  void: (id: string, body: VoidPaymentPayload) =>
    unwrap(
      financeClient.POST('/finance-payments/{id}/void', {
        params: { path: { id } },
        body,
      }),
    ),

  uploadProof: (id: string, file: File) =>
    unwrap(
      financeClient.PUT('/finance-payments/{id}/proof', {
        params: { path: { id } },
        ...uploadProofFormData(file),
      }),
    ),

  downloadProof: (id: string) =>
    unwrapBlob(
      financeClient.GET('/finance-payments/{id}/proof', {
        params: { path: { id } },
        parseAs: 'blob',
      }),
    ),
}
