import type {
  ApproveTransferConfirmationPayload,
  ListTransferConfirmationsQuery,
  PaginatedResult,
  RejectTransferConfirmationPayload,
  TransferConfirmationItem,
} from '../../shared/types'
import { transferConfirmationsApi } from '../api/transferConfirmationsApi'

export const transferConfirmationsService = {
  list: (
    query?: ListTransferConfirmationsQuery,
  ): Promise<PaginatedResult<TransferConfirmationItem>> =>
    transferConfirmationsApi.list(query),

  downloadProof: (id: string): Promise<Blob> =>
    transferConfirmationsApi.downloadProof(id),

  approve: (
    id: string,
    body?: ApproveTransferConfirmationPayload,
  ): Promise<TransferConfirmationItem> =>
    transferConfirmationsApi.approve(id, body),

  reject: (
    id: string,
    body: RejectTransferConfirmationPayload,
  ): Promise<TransferConfirmationItem> =>
    transferConfirmationsApi.reject(id, body),
}
