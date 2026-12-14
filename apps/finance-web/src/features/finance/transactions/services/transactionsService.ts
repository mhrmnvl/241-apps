import { transactionsApi } from '../api/transactionsApi'
import type {
  ApproveCashTransactionPayload,
  CashTransactionItem,
  CreateCashTransactionPayload,
  ListCashTransactionsQuery,
  PaginatedResult,
  RejectCashTransactionPayload,
  UpdateCashTransactionPayload,
  VoidCashTransactionPayload,
} from '../../shared/types'

export const transactionsService = {
  list: (
    query?: ListCashTransactionsQuery,
  ): Promise<PaginatedResult<CashTransactionItem>> =>
    transactionsApi.list(query),

  getById: (id: string): Promise<CashTransactionItem> =>
    transactionsApi.getById(id),

  create: (
    payload: CreateCashTransactionPayload,
  ): Promise<CashTransactionItem> => transactionsApi.create(payload),

  update: (
    id: string,
    payload: UpdateCashTransactionPayload,
  ): Promise<CashTransactionItem> => transactionsApi.update(id, payload),

  submit: (id: string): Promise<CashTransactionItem> =>
    transactionsApi.submit(id),

  approve: (
    id: string,
    payload?: ApproveCashTransactionPayload,
  ): Promise<CashTransactionItem> => transactionsApi.approve(id, payload),

  reject: (
    id: string,
    payload: RejectCashTransactionPayload,
  ): Promise<CashTransactionItem> => transactionsApi.reject(id, payload),

  void: (
    id: string,
    payload: VoidCashTransactionPayload,
  ): Promise<CashTransactionItem> => transactionsApi.void(id, payload),

  uploadProof: (id: string, file: File): Promise<CashTransactionItem> =>
    transactionsApi.uploadProof(id, file),

  downloadProof: (id: string): Promise<Blob> =>
    transactionsApi.downloadProof(id),
}
