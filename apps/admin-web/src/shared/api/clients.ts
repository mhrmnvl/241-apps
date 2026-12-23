import { createApiClient as createIdentityApiClient } from '@mts241alikhlash/identity-api'
import type { paths as IdentityPaths } from '@mts241alikhlash/identity-api'
import { createApiClient as createInventoryApiClient } from '@mts241alikhlash/inventory-api'
import type { paths as InventoryPaths } from '@mts241alikhlash/inventory-api'
import { createApiClient as createPortalApiClient } from '@mts241alikhlash/portal-api'
import type { paths as PortalPaths } from '@mts241alikhlash/portal-api'
import {
  createServiceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'

export const identityClient = createServiceClient<IdentityPaths>(
  createIdentityApiClient,
)

export const portalClient = createServiceClient<PortalPaths>(
  createPortalApiClient,
)

export const inventoryClient = createServiceClient<InventoryPaths>(
  createInventoryApiClient,
)

export { unwrap, unwrapBlob, unwrapPage }
