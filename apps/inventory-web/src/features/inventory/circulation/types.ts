import type { components } from '@mts241alikhlash/inventory-api'

type Schemas = components['schemas']

export type InventoryLoan = Schemas['InventoryLoanDto']
export type InventoryLoanItem = Schemas['InventoryLoanItemDto']
export type CreateLoanInput = Schemas['CreateLoanInput']
export type ReturnLoanInput = Schemas['ReturnLoanInput']
export type ReturnLoanItemInput = Schemas['ReturnLoanItemInput']
export type InventoryHistory = Schemas['InventoryHistoryDto']
export type InventoryTransactionType = Schemas['InventoryTransactionTypeDto']

export interface LoanListQuery {
  page?: number
  limit?: number
  keyword?: string
  statusId?: string
  requesterId?: string
}

export interface HistoryListQuery {
  page?: number
  limit?: number
  unitId?: string
}
