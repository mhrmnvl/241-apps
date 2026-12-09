import { createApiClient as createCorrespondenceApiClient } from '@mts241alikhlash/correspondence-api'
import type { paths as CorrespondencePaths } from '@mts241alikhlash/correspondence-api'
import {
  createServiceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'

export const correspondenceClient = createServiceClient<CorrespondencePaths>(
  createCorrespondenceApiClient,
)

export function uploadFormData(file: File): {
  body: { file: string }
  bodySerializer: () => FormData
} {
  const form = new FormData()
  form.append('file', file)
  return { body: { file: file.name }, bodySerializer: () => form }
}

export { unwrap, unwrapBlob, unwrapPage }
