import type { components } from '@mts241alikhlash/inventory-api'

type Schemas = components['schemas']

export type InventoryAsset = Schemas['InventoryAssetDto']
export type InventoryAssetUnit = Schemas['InventoryAssetUnitDto']
export type CreateAssetInput = Schemas['CreateAssetInput']
export type UpdateAssetInput = Schemas['UpdateAssetInput']
export type AddUnitsInput = Schemas['AddUnitsInput']
export type UpdateUnitInput = Schemas['UpdateUnitInput']

export interface AssetListQuery {
  page?: number
  limit?: number
  keyword?: string
  categoryId?: string
  locationId?: string
  statusId?: string
  conditionId?: string
  includeUnits?: boolean
}

export interface AssetUnitQuery {
  page?: number
  limit?: number
  lendable?: boolean
  search?: string
}

export interface LabelUnit {
  id: string
  unitNumber: string
  assetName: string
}
