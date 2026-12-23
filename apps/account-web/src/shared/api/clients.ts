import { createApiClient as createIdentityApiClient } from '@mts241alikhlash/identity-api'
import type { paths as IdentityPaths } from '@mts241alikhlash/identity-api'
import identityErrors from '@mts241alikhlash/web-shared/errors/identity.json'
import { createServiceClient } from '@mts241alikhlash/web-shared/utils/service-client'

export const identityClient = createServiceClient<IdentityPaths>(
  createIdentityApiClient,
  identityErrors,
)
