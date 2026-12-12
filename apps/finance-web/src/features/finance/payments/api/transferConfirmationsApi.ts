import {
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'
import { financeClient } from '@/shared/api/clients'
import type {
  ApproveTransferConfirmationPayload,
  ListTransferConfirmationsQuery,
  RejectTransferConfirmationPayload,
} from '../../shared/types'

export const transferConfirmationsApi = {
  list: (query?: ListTransferConfirmationsQuery) =>
    unwrapPage(
      financeClient.GET('/finance-payments/transfer-confirmations', {
        params: { query },
      }),
    ),

  downloadProof: (id: string) =>
    unwrapBlob(
      financeClient.GET('/finance-payments/transfer-confirmations/{id}/proof', {
        params: { path: { id } },
        parseAs: 'blob',
      }),
    ),

  approve: (id: string, body?: ApproveTransferConfirmationPayload) =>
    unwrap(
      financeClient.POST(
        '/finance-payments/transfer-confirmations/{id}/approve',
        {
          params: { path: { id } },
          body: body ?? {},
        },
      ),
    ),

  reject: (id: string, body: RejectTransferConfirmationPayload) =>
    unwrap(
      financeClient.POST(
        '/finance-payments/transfer-confirmations/{id}/reject',
        {
          params: { path: { id } },
          body,
        },
      ),
    ),
}
