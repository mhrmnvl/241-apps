import { createApiClient as createAcademicApiClient } from '@mts241alikhlash/academic-api'
import type { paths as AcademicPaths } from '@mts241alikhlash/academic-api'
import { createApiClient as createAdmissionApiClient } from '@mts241alikhlash/admission-api'
import type { paths as AdmissionPaths } from '@mts241alikhlash/admission-api'
import { createApiClient as createIdentityApiClient } from '@mts241alikhlash/identity-api'
import type { paths as IdentityPaths } from '@mts241alikhlash/identity-api'
import {
  createServiceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'

export const admissionClient = createServiceClient<AdmissionPaths>(
  createAdmissionApiClient,
)

export const academicClient = createServiceClient<AcademicPaths>(
  createAcademicApiClient,
)

export const identityClient = createServiceClient<IdentityPaths>(
  createIdentityApiClient,
)

export function publicApiUrl(path: string): string {
  const base = (import.meta.env.VITE_API_BASE_URL ?? '').replace(/\/+$/, '')
  const normalized = path.startsWith('/') ? path : `/${path}`
  return `${base}${normalized}`
}

export { unwrap, unwrapBlob, unwrapPage }
