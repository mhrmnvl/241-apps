import { admissionClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  ApplicationDetailDto,
  ApplicationListQuery,
  ApplicationReviewDto,
  ApplicationSummaryDto,
  EnrollApplicantRequest,
} from '../types'

export async function listApplications(query: ApplicationListQuery = {}) {
  return unwrapPage<ApplicationSummaryDto>(
    admissionClient.GET('/admissions/applications', {
      params: { query },
    }),
  )
}

export async function getApplicationDetail(
  id: string,
): Promise<ApplicationReviewDto> {
  return unwrap(
    admissionClient.GET('/admissions/applications/{id}', {
      params: { path: { id } },
    }),
  )
}

export async function verifyApplicationDocument(
  id: string,
  docId: string,
  status: 'APPROVED' | 'REJECTED',
  note?: string,
): Promise<void> {
  await unwrap(
    admissionClient.PATCH(
      '/admissions/applications/{id}/documents/{docId}/verify',
      {
        params: { path: { id, docId } },
        body: { status, note: note ?? null },
      },
    ),
  )
}

export async function verifyApplicationPayment(
  id: string,
  status: 'VERIFIED' | 'REJECTED',
  note?: string,
): Promise<void> {
  await unwrap(
    admissionClient.PATCH('/admissions/applications/{id}/payment/verify', {
      params: { path: { id } },
      body: { status, note: note ?? null },
    }),
  )
}

export async function requestApplicationRevision(
  id: string,
  note: string,
): Promise<ApplicationDetailDto> {
  return unwrap(
    admissionClient.POST('/admissions/applications/{id}/request-revision', {
      params: { path: { id } },
      body: { note },
    }),
  )
}

export async function verifyApplication(
  id: string,
): Promise<ApplicationDetailDto> {
  return unwrap(
    admissionClient.POST('/admissions/applications/{id}/verify', {
      params: { path: { id } },
    }),
  )
}

export async function acceptApplication(
  id: string,
  note?: string,
): Promise<ApplicationDetailDto> {
  return unwrap(
    admissionClient.POST('/admissions/applications/{id}/accept', {
      params: { path: { id } },
      body: { note: note ?? null },
    }),
  )
}

export async function rejectApplication(
  id: string,
  reason: string,
): Promise<ApplicationDetailDto> {
  return unwrap(
    admissionClient.POST('/admissions/applications/{id}/reject', {
      params: { path: { id } },
      body: { reason },
    }),
  )
}

export async function enrollApplication(
  id: string,
  body: EnrollApplicantRequest,
): Promise<ApplicationDetailDto> {
  return unwrap(
    admissionClient.POST('/admissions/applications/{id}/enroll', {
      params: { path: { id } },
      body,
    }),
  )
}
