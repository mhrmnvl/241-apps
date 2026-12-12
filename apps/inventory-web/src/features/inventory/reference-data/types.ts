import type { components } from '@mts241alikhlash/inventory-api'

type Schemas = components['schemas']

export type InventoryMetadata = Schemas['InventoryMetadataDto']
export type InventoryCategory = Schemas['InventoryCategoryDto']
export type InventoryFundingSource = Schemas['InventoryFundingSourceDto']
export type InventoryLocation = Schemas['InventoryLocationDto']
export type InventoryCondition = Schemas['InventoryConditionDto']
export type InventoryStatus = Schemas['InventoryStatusDto']
export type InventoryStatusKey = Schemas['InventoryStatusKey']

export type CreateCategoryInput = Schemas['CreateCategoryInput']
export type UpdateCategoryInput = Schemas['UpdateCategoryInput']
export type CreateFundingSourceInput = Schemas['CreateFundingSourceInput']
export type UpdateFundingSourceInput = Schemas['UpdateFundingSourceInput']
export type CreateLocationInput = Schemas['CreateLocationInput']
export type UpdateLocationInput = Schemas['UpdateLocationInput']
export type CreateConditionInput = Schemas['CreateConditionInput']
export type UpdateConditionInput = Schemas['UpdateConditionInput']
export type CreateStatusInput = Schemas['CreateStatusInput']
export type UpdateStatusInput = Schemas['UpdateStatusInput']

export const EMPTY_INVENTORY_METADATA: InventoryMetadata = {
  categories: [],
  locations: [],
  conditions: [],
  statuses: [],
  fundingSources: [],
}

export const SYSTEM_KEY_LABELS: Record<InventoryStatusKey, string> = {
  AVAILABLE: 'Tersedia',
  LOAN_PENDING: 'Menunggu Persetujuan',
  LOAN_APPROVED: 'Pinjam Disetujui',
  LOANED: 'Sedang Dipinjam',
  LOAN_RETURNED: 'Baru Dikembalikan',
  LOAN_REJECTED: 'Pinjam Ditolak',
}

export const SYSTEM_KEY_OPTIONS: {
  value: InventoryStatusKey
  label: string
}[] = [
  { value: 'AVAILABLE', label: 'Tersedia (unit siap dipinjam)' },
  { value: 'LOAN_PENDING', label: 'Menunggu Persetujuan Pinjam' },
  { value: 'LOAN_APPROVED', label: 'Pinjam Disetujui' },
  { value: 'LOANED', label: 'Sedang Dipinjam' },
  { value: 'LOAN_RETURNED', label: 'Baru Dikembalikan' },
  { value: 'LOAN_REJECTED', label: 'Pinjam Ditolak' },
]

export const LOAN_MANAGED_STATUS_KEYS: readonly InventoryStatusKey[] = [
  'LOAN_PENDING',
  'LOAN_APPROVED',
  'LOANED',
  'LOAN_RETURNED',
  'LOAN_REJECTED',
]

export const LOCKED_UNIT_STATUS_KEYS: readonly InventoryStatusKey[] = [
  'LOAN_PENDING',
  'LOANED',
]

export function isLoanManagedStatusKey(
  key: InventoryStatusKey | null | undefined,
): boolean {
  return (
    key !== null && key !== undefined && LOAN_MANAGED_STATUS_KEYS.includes(key)
  )
}

export function isLockedUnitStatusKey(
  key: InventoryStatusKey | null | undefined,
): boolean {
  return (
    key !== null && key !== undefined && LOCKED_UNIT_STATUS_KEYS.includes(key)
  )
}
