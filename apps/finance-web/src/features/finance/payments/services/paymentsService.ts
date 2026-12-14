import type {
  CreatePaymentPayload,
  ListPaymentsQuery,
  PaginatedResult,
  PaymentReceiptItem,
  StudentPaymentItem,
  VoidPaymentPayload,
} from '../../shared/types'
import { paymentsApi } from '../api/paymentsApi'

export const paymentsService = {
  list: (
    query?: ListPaymentsQuery,
  ): Promise<PaginatedResult<StudentPaymentItem>> => paymentsApi.list(query),

  getById: (id: string): Promise<StudentPaymentItem> => paymentsApi.getById(id),

  getReceipt: (id: string): Promise<PaymentReceiptItem> =>
    paymentsApi.getReceipt(id),

  create: (payload: CreatePaymentPayload): Promise<StudentPaymentItem> =>
    paymentsApi.create(payload),

  void: (
    id: string,
    payload: VoidPaymentPayload,
  ): Promise<StudentPaymentItem> => paymentsApi.void(id, payload),

  uploadProof: (id: string, file: File): Promise<StudentPaymentItem> =>
    paymentsApi.uploadProof(id, file),

  downloadProof: (id: string): Promise<Blob> => paymentsApi.downloadProof(id),
}
