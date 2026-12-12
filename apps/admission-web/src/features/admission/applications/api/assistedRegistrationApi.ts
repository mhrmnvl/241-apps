import { admissionClient, unwrap } from '@/shared/api/clients'
import type { PaymentProofPayload } from '../../applicant/types'
import type {
  AdminRegisterApplicantRequest,
  AdmissionAttachmentDto,
  ApplicationDetailDto,
  RegisteredApplicantDto,
  UpdateMyApplicationRequest,
} from '../types'

export async function adminRegisterApplicant(
  body: AdminRegisterApplicantRequest,
): Promise<RegisteredApplicantDto> {
  return unwrap(admissionClient.POST('/admissions/applications', { body }))
}

export async function adminUpdateApplicationForm(
  id: string,
  body: UpdateMyApplicationRequest,
): Promise<ApplicationDetailDto> {
  return unwrap(
    admissionClient.PATCH('/admissions/applications/{id}/form', {
      params: { path: { id } },
      body,
    }),
  )
}

export async function adminUploadAttachment(
  id: string,
  file: File,
): Promise<AdmissionAttachmentDto> {
  const formData = new FormData()
  formData.append('file', file)
  return unwrap(
    admissionClient.POST('/admissions/applications/{id}/attachments', {
      params: { path: { id } },
      body: { file: file.name },
      bodySerializer: () => formData,
    }),
  )
}

export async function adminUploadDocument(
  id: string,
  typeCode: string,
  file: File,
): Promise<void> {
  const formData = new FormData()
  formData.append('file', file)
  await unwrap(
    admissionClient.PUT('/admissions/applications/{id}/documents/{typeCode}', {
      params: { path: { id, typeCode } },
      body: { file: file.name },
      bodySerializer: () => formData,
    }),
  )
}

export async function adminUploadPaymentProof(
  id: string,
  payload: PaymentProofPayload,
  file: File,
): Promise<void> {
  const formData = new FormData()
  formData.append('file', file)
  formData.append('bankAccountId', payload.bankAccountId)
  formData.append('bankName', payload.bankName)
  formData.append('senderAccountName', payload.senderAccountName)
  formData.append('transferDate', payload.transferDate)
  await unwrap(
    admissionClient.PUT('/admissions/applications/{id}/payment', {
      params: { path: { id } },
      body: {
        file: file.name,
        bankAccountId: payload.bankAccountId,
        bankName: payload.bankName,
        senderAccountName: payload.senderAccountName,
        transferDate: payload.transferDate,
      },
      bodySerializer: () => formData,
    }),
  )
}

export async function adminSubmitApplication(
  id: string,
): Promise<ApplicationDetailDto> {
  return unwrap(
    admissionClient.POST('/admissions/applications/{id}/submit', {
      params: { path: { id } },
    }),
  )
}
