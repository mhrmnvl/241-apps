import { transfersApi } from '../api/transfersApi'
import type {
  CashTransferItem,
  CreateCashTransferPayload,
  CreateFundTransferPayload,
  FundTransferItem,
  ListTransfersQuery,
  PaginatedResult,
  VoidTransferPayload,
} from '../../shared/types'

export const transfersService = {
  listCashTransfers: (
    query?: ListTransfersQuery,
  ): Promise<PaginatedResult<CashTransferItem>> =>
    transfersApi.listCashTransfers(query),

  createCashTransfer: (
    payload: CreateCashTransferPayload,
  ): Promise<CashTransferItem> => transfersApi.createCashTransfer(payload),

  voidCashTransfer: (
    id: string,
    payload: VoidTransferPayload,
  ): Promise<CashTransferItem> => transfersApi.voidCashTransfer(id, payload),

  listFundTransfers: (
    query?: ListTransfersQuery,
  ): Promise<PaginatedResult<FundTransferItem>> =>
    transfersApi.listFundTransfers(query),

  createFundTransfer: (
    payload: CreateFundTransferPayload,
  ): Promise<FundTransferItem> => transfersApi.createFundTransfer(payload),

  voidFundTransfer: (
    id: string,
    payload: VoidTransferPayload,
  ): Promise<FundTransferItem> => transfersApi.voidFundTransfer(id, payload),
}
