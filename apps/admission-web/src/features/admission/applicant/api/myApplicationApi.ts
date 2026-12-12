import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { admissionClient, unwrap } from '@/shared/api/clients'
import { ensureMyApplication } from '../../auth/api/publicAuthApi'
import type {
  AdmissionAttachmentDto,
  AnnouncementDto,
  ApplicationDetailDto,
  MyApplicationDto,
  NotificationListResult,
  PaymentProofPayload,
  UpdateMyApplicationRequest,
} from '../types'

export { ensureMyApplication }

export async function getMyApplication(): Promise<MyApplicationDto> {
  return unwrap(admissionClient.GET('/admissions/my-application'))
}

export async function updateMyApplication(
  body: UpdateMyApplicationRequest,
): Promise<ApplicationDetailDto> {
  return unwrap(admissionClient.PATCH('/admissions/my-application', { body }))
}

export async function submitMyApplication(): Promise<ApplicationDetailDto> {
  return unwrap(admissionClient.POST('/admissions/my-application/submit'))
}

export async function uploadMyAttachment(
  file: File,
): Promise<AdmissionAttachmentDto> {
  const formData = new FormData()
  formData.append('file', file)
  return unwrap(
    admissionClient.POST('/admissions/my-application/attachments', {
      body: { file: file.name },
      bodySerializer: () => formData,
    }),
  )
}

export async function uploadMyDocument(
  typeCode: string,
  file: File,
): Promise<void> {
  const formData = new FormData()
  formData.append('file', file)
  await unwrap(
    admissionClient.PUT('/admissions/my-application/documents/{typeCode}', {
      params: { path: { typeCode } },
      body: { file: file.name },
      bodySerializer: () => formData,
    }),
  )
}

export async function uploadMyPaymentProof(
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
    admissionClient.PUT('/admissions/my-application/payment', {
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

export async function getMyNotifications(): Promise<NotificationListResult> {
  const { data, error, response } = await admissionClient.GET(
    '/admissions/my-application/notifications',
  )
  if (!response.ok || !data) {
    throw new ServiceRequestError(
      response.status,
      error && typeof error === 'object' ? { message: error.message } : {},
    )
  }
  return {
    data: data.data,
    unreadCount: data.meta.unreadCount,
  }
}

export async function markAllNotificationsRead(): Promise<void> {
  await unwrap(admissionClient.PATCH('/admissions/notifications/read-all'))
}

export async function getApplicantAnnouncements(): Promise<AnnouncementDto[]> {
  return unwrap(admissionClient.GET('/admissions/announcements'))
}
