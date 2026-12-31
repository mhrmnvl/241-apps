import { createApiClient as createAcademicApiClient } from '@mts241alikhlash/academic-api'
import type { paths as AcademicPaths } from '@mts241alikhlash/academic-api'
import { createApiClient as createAdmissionApiClient } from '@mts241alikhlash/admission-api'
import type { paths as AdmissionPaths } from '@mts241alikhlash/admission-api'
import { createApiClient as createIdentityApiClient } from '@mts241alikhlash/identity-api'
import type { paths as IdentityPaths } from '@mts241alikhlash/identity-api'
import { createApiClient as createPortalApiClient } from '@mts241alikhlash/portal-api'
import type { paths as PortalPaths } from '@mts241alikhlash/portal-api'
import identityErrors from '@mts241alikhlash/web-shared/errors/identity.json'
import studentErrors from '@mts241alikhlash/web-shared/errors/student.json'
import admissionErrors from '@mts241alikhlash/web-shared/errors/admission.json'
import academicErrors from '@mts241alikhlash/web-shared/errors/academic.json'
import portalErrors from '@mts241alikhlash/web-shared/errors/portal.json'
import {
  createServiceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'

export const admissionClient = createServiceClient<AdmissionPaths>(
  createAdmissionApiClient,
  { ...studentErrors, ...admissionErrors },
)

export const academicClient = createServiceClient<AcademicPaths>(
  createAcademicApiClient,
  academicErrors,
)

export const identityClient = createServiceClient<IdentityPaths>(
  createIdentityApiClient,
  identityErrors,
)

export const portalClient = createServiceClient<PortalPaths>(
  createPortalApiClient,
  portalErrors,
)

export function publicApiUrl(path: string): string {
  const base = (import.meta.env.VITE_API_BASE_URL ?? '').replace(/\/+$/, '')
  const normalized = path.startsWith('/') ? path : `/${path}`
  return `${base}${normalized}`
}

export { unwrap, unwrapBlob, unwrapPage }
