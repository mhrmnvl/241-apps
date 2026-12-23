import { createApiClient as createPortalApiClient } from '@mts241alikhlash/portal-api'
import type { paths as PortalPaths } from '@mts241alikhlash/portal-api'
import {
  ServiceRequestError,
  createServiceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'

export const portalClient = createServiceClient<PortalPaths>(
  createPortalApiClient,
)

export function resolvePublicMediaUrl(
  fileId: string,
  variant?: 'preview',
): string {
  const base = `/portal/public/media/${encodeURIComponent(fileId)}`
  return variant === 'preview' ? `${base}?variant=preview` : base
}

export { ServiceRequestError, unwrap, unwrapBlob, unwrapPage }
