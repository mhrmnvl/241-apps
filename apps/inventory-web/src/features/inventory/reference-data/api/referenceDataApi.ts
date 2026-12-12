import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { inventoryClient } from '@/shared/api/clients'
import type {
  CreateCategoryInput,
  CreateConditionInput,
  CreateFundingSourceInput,
  CreateLocationInput,
  CreateStatusInput,
  InventoryCategory,
  InventoryCondition,
  InventoryFundingSource,
  InventoryLocation,
  InventoryMetadata,
  InventoryStatus,
  UpdateCategoryInput,
  UpdateConditionInput,
  UpdateFundingSourceInput,
  UpdateLocationInput,
  UpdateStatusInput,
} from '../types'

function searchQuery(search?: string) {
  const trimmed = search?.trim()
  return trimmed ? { search: trimmed } : undefined
}

export const referenceDataApi = {
  getMetadata: (): Promise<InventoryMetadata> =>
    unwrap(inventoryClient.GET('/inventory/metadata')),

  listCategories: (search?: string): Promise<InventoryCategory[]> =>
    unwrap(
      inventoryClient.GET('/inventory/categories', {
        params: { query: searchQuery(search) },
      }),
    ),
  createCategory: (body: CreateCategoryInput): Promise<InventoryCategory> =>
    unwrap(inventoryClient.POST('/inventory/categories', { body })),
  updateCategory: (
    id: string,
    body: UpdateCategoryInput,
  ): Promise<InventoryCategory> =>
    unwrap(
      inventoryClient.PATCH('/inventory/categories/{id}', {
        params: { path: { id } },
        body,
      }),
    ),
  deleteCategory: async (id: string): Promise<void> => {
    await unwrap(
      inventoryClient.DELETE('/inventory/categories/{id}', {
        params: { path: { id } },
      }),
    )
  },

  listFundingSources: (search?: string): Promise<InventoryFundingSource[]> =>
    unwrap(
      inventoryClient.GET('/inventory/funding-sources', {
        params: { query: searchQuery(search) },
      }),
    ),
  createFundingSource: (
    body: CreateFundingSourceInput,
  ): Promise<InventoryFundingSource> =>
    unwrap(inventoryClient.POST('/inventory/funding-sources', { body })),
  updateFundingSource: (
    id: string,
    body: UpdateFundingSourceInput,
  ): Promise<InventoryFundingSource> =>
    unwrap(
      inventoryClient.PATCH('/inventory/funding-sources/{id}', {
        params: { path: { id } },
        body,
      }),
    ),
  deleteFundingSource: async (id: string): Promise<void> => {
    await unwrap(
      inventoryClient.DELETE('/inventory/funding-sources/{id}', {
        params: { path: { id } },
      }),
    )
  },

  listLocations: (search?: string): Promise<InventoryLocation[]> =>
    unwrap(
      inventoryClient.GET('/inventory/locations', {
        params: { query: searchQuery(search) },
      }),
    ),
  createLocation: (body: CreateLocationInput): Promise<InventoryLocation> =>
    unwrap(inventoryClient.POST('/inventory/locations', { body })),
  updateLocation: (
    id: string,
    body: UpdateLocationInput,
  ): Promise<InventoryLocation> =>
    unwrap(
      inventoryClient.PATCH('/inventory/locations/{id}', {
        params: { path: { id } },
        body,
      }),
    ),
  deleteLocation: async (id: string): Promise<void> => {
    await unwrap(
      inventoryClient.DELETE('/inventory/locations/{id}', {
        params: { path: { id } },
      }),
    )
  },

  listConditions: (search?: string): Promise<InventoryCondition[]> =>
    unwrap(
      inventoryClient.GET('/inventory/conditions', {
        params: { query: searchQuery(search) },
      }),
    ),
  createCondition: (body: CreateConditionInput): Promise<InventoryCondition> =>
    unwrap(inventoryClient.POST('/inventory/conditions', { body })),
  updateCondition: (
    id: string,
    body: UpdateConditionInput,
  ): Promise<InventoryCondition> =>
    unwrap(
      inventoryClient.PATCH('/inventory/conditions/{id}', {
        params: { path: { id } },
        body,
      }),
    ),
  deleteCondition: async (id: string): Promise<void> => {
    await unwrap(
      inventoryClient.DELETE('/inventory/conditions/{id}', {
        params: { path: { id } },
      }),
    )
  },

  listStatuses: (search?: string): Promise<InventoryStatus[]> =>
    unwrap(
      inventoryClient.GET('/inventory/statuses', {
        params: { query: searchQuery(search) },
      }),
    ),
  createStatus: (body: CreateStatusInput): Promise<InventoryStatus> =>
    unwrap(inventoryClient.POST('/inventory/statuses', { body })),
  updateStatus: (
    id: string,
    body: UpdateStatusInput,
  ): Promise<InventoryStatus> =>
    unwrap(
      inventoryClient.PATCH('/inventory/statuses/{id}', {
        params: { path: { id } },
        body,
      }),
    ),
  deleteStatus: async (id: string): Promise<void> => {
    await unwrap(
      inventoryClient.DELETE('/inventory/statuses/{id}', {
        params: { path: { id } },
      }),
    )
  },
}
