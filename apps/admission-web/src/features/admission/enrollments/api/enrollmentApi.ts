import { admissionClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  ComposeNisRequest,
  EnrollmentMetaDto,
  EnrollmentQueueQuery,
  EnrollmentRowDto,
  LockNisRequest,
  NisComposeDto,
  NisLockDto,
  NisPreviewDto,
  PlacementDto,
  ProcessEnrollmentsDto,
  ProcessEnrollmentsRequest,
  SetPlacementRequest,
} from '../types'

export async function getEnrollmentsQueue(query: EnrollmentQueueQuery = {}) {
  return unwrapPage<EnrollmentRowDto, EnrollmentMetaDto>(
    admissionClient.GET('/admissions/enrollments', {
      params: { query },
    }),
  )
}

export async function previewNis(
  academicYearId: string,
): Promise<NisPreviewDto> {
  return unwrap(
    admissionClient.GET('/admissions/enrollments/nis-preview', {
      params: { query: { academicYearId } },
    }),
  )
}

export async function composeNis(
  body: ComposeNisRequest,
): Promise<NisComposeDto> {
  return unwrap(admissionClient.POST('/admissions/enrollments/nis', { body }))
}

export async function lockNis(body: LockNisRequest): Promise<NisLockDto> {
  return unwrap(
    admissionClient.POST('/admissions/enrollments/nis-lock', { body }),
  )
}

export async function processEnrollments(
  body: ProcessEnrollmentsRequest,
): Promise<ProcessEnrollmentsDto> {
  return unwrap(
    admissionClient.POST('/admissions/enrollments/process', { body }),
  )
}

export async function setPlacement(
  applicationId: string,
  body: SetPlacementRequest,
): Promise<PlacementDto> {
  return unwrap(
    admissionClient.PATCH('/admissions/enrollments/{applicationId}/placement', {
      params: { path: { applicationId } },
      body,
    }),
  )
}
