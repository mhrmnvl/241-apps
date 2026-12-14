import type {
  CashierDepositDetailItem,
  CashierDepositItem,
  CreateCashierDepositPayload,
  ListCashierDepositsQuery,
  ListUnremittedPaymentsQuery,
  PaginatedResult,
  RejectCashierDepositPayload,
  UnremittedCashReceiptItem,
  UpdateCashierDepositPayload,
} from '../../shared/types'
import { depositsApi } from '../api/depositsApi'

export const depositsService = {
  listUnremitted: async (
    query?: ListUnremittedPaymentsQuery,
  ): Promise<UnremittedCashReceiptItem[]> =>
    (await depositsApi.listUnremitted(query)) ?? [],

  list: (
    query?: ListCashierDepositsQuery,
  ): Promise<PaginatedResult<CashierDepositItem>> => depositsApi.list(query),

  getById: (id: string): Promise<CashierDepositDetailItem> =>
    depositsApi.getById(id),

  create: (body: CreateCashierDepositPayload): Promise<CashierDepositItem> =>
    depositsApi.create(body),

  update: (
    id: string,
    body: UpdateCashierDepositPayload,
  ): Promise<CashierDepositItem> => depositsApi.update(id, body),

  submit: (id: string): Promise<CashierDepositItem> => depositsApi.submit(id),

  receive: (id: string): Promise<CashierDepositItem> => depositsApi.receive(id),

  reject: (
    id: string,
    body: RejectCashierDepositPayload,
  ): Promise<CashierDepositItem> => depositsApi.reject(id, body),
}
