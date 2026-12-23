import { createApiClient as createCounselingApiClient } from '@mts241alikhlash/counseling-api'
import type { paths as CounselingPaths } from '@mts241alikhlash/counseling-api'
import counselingErrors from '@mts241alikhlash/web-shared/errors/counseling.json'
import {
  createServiceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'

export const counselingClient = createServiceClient<CounselingPaths>(
  createCounselingApiClient,
  counselingErrors,
)

export { unwrap, unwrapBlob, unwrapPage }
