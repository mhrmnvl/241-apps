import { createApiClient as createLibraryApiClient } from '@mts241alikhlash/library-api'
import type { paths as LibraryPaths } from '@mts241alikhlash/library-api'
import { createServiceClient } from '@mts241alikhlash/web-shared/utils/service-client'

export const libraryClient = createServiceClient<LibraryPaths>(
  createLibraryApiClient,
)
