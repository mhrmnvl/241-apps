import { createApiClient as createCounselingApiClient } from '@mts241alikhlash/counseling-api'
import type { paths as CounselingPaths } from '@mts241alikhlash/counseling-api'
import {
  createServiceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'

export const counselingClient = createServiceClient<CounselingPaths>(
  createCounselingApiClient,
)

export { unwrap, unwrapBlob, unwrapPage }
