import { createApiClient as createInventoryApiClient } from '@mts241alikhlash/inventory-api'
import type { paths as InventoryPaths } from '@mts241alikhlash/inventory-api'
import inventoryErrors from '@mts241alikhlash/web-shared/errors/inventory.json'
import { createServiceClient } from '@mts241alikhlash/web-shared/utils/service-client'

export const inventoryClient = createServiceClient<InventoryPaths>(
  createInventoryApiClient,
  inventoryErrors,
)
