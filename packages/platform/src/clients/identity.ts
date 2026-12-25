import { createApiClient } from '@mts241alikhlash/identity-api'
import type { components, paths } from '@mts241alikhlash/identity-api'
import identityErrors from '@mts241alikhlash/web-shared/errors/identity.json'
import { createServiceClient } from '@mts241alikhlash/web-shared/utils/service-client'

export type Schemas = components['schemas']

export const identityClient = createServiceClient<paths>(
  createApiClient,
  identityErrors,
)
