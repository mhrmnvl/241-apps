import {
  unwrap,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'
import { inventoryClient } from '@/shared/api/clients'
import type {
  AddUnitsInput,
  AssetListQuery,
  AssetUnitQuery,
  CreateAssetInput,
  InventoryAsset,
  InventoryAssetUnit,
  UpdateAssetInput,
  UpdateUnitInput,
} from '../types'

export const assetApi = {
  list: (query?: AssetListQuery) =>
    unwrapPage<InventoryAsset>(
      inventoryClient.GET('/inventory/assets', {
        params: { query },
      }),
    ),

  getById: (id: string): Promise<InventoryAsset> =>
    unwrap(
      inventoryClient.GET('/inventory/assets/{id}', {
        params: { path: { id } },
      }),
    ),

  create: (body: CreateAssetInput): Promise<InventoryAsset> =>
    unwrap(inventoryClient.POST('/inventory/assets', { body })),

  update: (id: string, body: UpdateAssetInput): Promise<InventoryAsset> =>
    unwrap(
      inventoryClient.PATCH('/inventory/assets/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: async (id: string): Promise<void> => {
    await unwrap(
      inventoryClient.DELETE('/inventory/assets/{id}', {
        params: { path: { id } },
      }),
    )
  },

  addUnits: (
    assetId: string,
    body: AddUnitsInput,
  ): Promise<InventoryAssetUnit[]> =>
    unwrap(
      inventoryClient.POST('/inventory/assets/{id}/units', {
        params: { path: { id: assetId } },
        body,
      }),
    ),

  listUnits: (query?: AssetUnitQuery) =>
    unwrapPage<InventoryAssetUnit>(
      inventoryClient.GET('/inventory/asset-units', {
        params: { query },
      }),
    ),

  updateUnit: (
    id: string,
    body: UpdateUnitInput,
  ): Promise<InventoryAssetUnit> =>
    unwrap(
      inventoryClient.PATCH('/inventory/asset-units/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  removeUnit: async (id: string): Promise<void> => {
    await unwrap(
      inventoryClient.DELETE('/inventory/asset-units/{id}', {
        params: { path: { id } },
      }),
    )
  },
}
