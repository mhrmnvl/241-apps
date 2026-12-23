import { createApiClient as createIdentityApiClient } from '@mts241alikhlash/identity-api'
import type { paths as IdentityPaths } from '@mts241alikhlash/identity-api'
import { createApiClient as createInventoryApiClient } from '@mts241alikhlash/inventory-api'
import type { paths as InventoryPaths } from '@mts241alikhlash/inventory-api'
import { createApiClient as createPortalApiClient } from '@mts241alikhlash/portal-api'
import type { paths as PortalPaths } from '@mts241alikhlash/portal-api'
import identityErrors from '@mts241alikhlash/web-shared/errors/identity.json'
import inventoryErrors from '@mts241alikhlash/web-shared/errors/inventory.json'
import portalErrors from '@mts241alikhlash/web-shared/errors/portal.json'
import {
  createServiceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'

export const identityClient = createServiceClient<IdentityPaths>(
  createIdentityApiClient,
  identityErrors,
)

export const portalClient = createServiceClient<PortalPaths>(
  createPortalApiClient,
  portalErrors,
)

export const inventoryClient = createServiceClient<InventoryPaths>(
  createInventoryApiClient,
  inventoryErrors,
)

export { unwrap, unwrapBlob, unwrapPage }
