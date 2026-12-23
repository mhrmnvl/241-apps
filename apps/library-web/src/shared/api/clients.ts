import { createApiClient as createLibraryApiClient } from '@mts241alikhlash/library-api'
import type { paths as LibraryPaths } from '@mts241alikhlash/library-api'
import libraryErrors from '@mts241alikhlash/web-shared/errors/library.json'
import { createServiceClient } from '@mts241alikhlash/web-shared/utils/service-client'

export const libraryClient = createServiceClient<LibraryPaths>(
  createLibraryApiClient,
  libraryErrors,
)
