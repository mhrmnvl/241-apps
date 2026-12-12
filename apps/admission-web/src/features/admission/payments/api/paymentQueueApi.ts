import { admissionClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  EligibleApplicationDto,
  PaymentDecisionDto,
  PaymentQueueMetaDto,
  PaymentQueueQuery,
  PaymentQueueRowDto,
  StaffPaymentPayload,
} from '../types'

export async function getPaymentQueue(query: PaymentQueueQuery = {}) {
  return unwrapPage<PaymentQueueRowDto, PaymentQueueMetaDto>(
    admissionClient.GET('/admissions/payments', {
      params: { query },
    }),
  )
}

export async function getEligibleApplications(
  search?: string,
): Promise<EligibleApplicationDto[]> {
  return unwrap(
    admissionClient.GET('/admissions/payments/eligible-applications', {
      params: { query: search ? { search } : {} },
    }),
  )
}

export async function addStaffPayment(
  payload: StaffPaymentPayload,
  file: File,
): Promise<PaymentDecisionDto> {
  const formData = new FormData()
  formData.append('applicationId', payload.applicationId)
  formData.append('bankAccountId', payload.bankAccountId)
  formData.append('bankName', payload.bankName)
  formData.append('senderAccountName', payload.senderAccountName)
  formData.append('transferDate', payload.transferDate)
  formData.append('file', file)
  return unwrap(
    admissionClient.POST('/admissions/payments', {
      body: {
        applicationId: payload.applicationId,
        bankAccountId: payload.bankAccountId,
        bankName: payload.bankName,
        senderAccountName: payload.senderAccountName,
        transferDate: payload.transferDate,
        file: file.name,
      },
      bodySerializer: () => formData,
    }),
  )
}

export async function verifyQueuePayment(
  applicationId: string,
  status: 'VERIFIED' | 'REJECTED',
  note?: string,
): Promise<PaymentDecisionDto> {
  return unwrap(
    admissionClient.PATCH('/admissions/payments/{applicationId}/verify', {
      params: { path: { applicationId } },
      body: { status, note: note ?? null },
    }),
  )
}

export async function cancelQueuePayment(
  applicationId: string,
  note: string,
): Promise<PaymentDecisionDto> {
  return unwrap(
    admissionClient.POST('/admissions/payments/{applicationId}/cancel', {
      params: { path: { applicationId } },
      body: { note },
    }),
  )
}
