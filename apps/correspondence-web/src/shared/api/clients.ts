import { createApiClient as createCorrespondenceApiClient } from '@mts241alikhlash/correspondence-api'
import type { paths as CorrespondencePaths } from '@mts241alikhlash/correspondence-api'
import correspondenceErrors from '@mts241alikhlash/web-shared/errors/correspondence.json'
import {
  createServiceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'

export const correspondenceClient = createServiceClient<CorrespondencePaths>(
  createCorrespondenceApiClient,
  correspondenceErrors,
)

export { unwrap, unwrapBlob, unwrapPage }
