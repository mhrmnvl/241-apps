import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { ref } from 'vue'
import type {
  ApplicationFormSource,
  PaymentProofPayload,
} from '../../applicant/types'
import { admissionKeys } from '../../shared/queryKeys'
import { getApplicationDetail } from '../api/applicationAdminApi'
import {
  adminRegisterApplicant,
  adminSubmitApplication,
  adminUpdateApplicationForm,
  adminUploadAttachment,
  adminUploadDocument,
  adminUploadPaymentProof,
} from '../api/assistedRegistrationApi'
import type {
  ApplicantCredentials,
  RegisterApplicantPayload,
  UpdateMyApplicationRequest,
} from '../types'

export function useAdminRegistration() {
  const queryClient = useQueryClient()
  const registerError = ref<string | null>(null)
  const credentials = ref<ApplicantCredentials | null>(null)

  const registerMutation = useMutation({
    mutationFn: (payload: RegisterApplicantPayload) =>
      adminRegisterApplicant({
        fullName: payload.fullName,
        email: payload.email,
        phone: payload.phone || null,
        password: payload.password,
        passwordConfirm: payload.passwordConfirm,
        waveId: payload.waveId,
        admissionType: payload.admissionType,
        targetGradeId: payload.targetGradeId,
      }),
    onMutate: () => {
      registerError.value = null
    },
    onSuccess: async (created, payload) => {
      credentials.value = {
        applicationId: created.id,
        registrationNumber: created.registrationNumber,
        email: payload.email,
        password: payload.password,
      }
      await queryClient.invalidateQueries({
        queryKey: admissionKeys.applications.all,
      })
    },
    onError: (err: unknown) => {
      registerError.value = readServiceError(
        err,
        'Gagal mendaftarkan calon santri.',
      )
    },
  })

  return {
    registerError,
    credentials,
    isRegistering: registerMutation.isPending,
    registerApplicant: (payload: RegisterApplicantPayload) =>
      registerMutation.mutateAsync(payload),
    clearCredentials: () => {
      credentials.value = null
    },
  }
}

export function createAdminApplicationFormSource(
  applicationId: string,
  invalidate: () => Promise<void>,
): ApplicationFormSource {
  return {
    fetchApplication: () => getApplicationDetail(applicationId),
    updateStep: async (payload: UpdateMyApplicationRequest) => {
      const updated = await adminUpdateApplicationForm(applicationId, payload)
      await invalidate()
      return updated
    },
    uploadAttachment: async (file: File) => {
      const uploaded = await adminUploadAttachment(applicationId, file)
      return { id: uploaded.id }
    },
    uploadDocument: async (typeCode: string, file: File) => {
      await adminUploadDocument(applicationId, typeCode, file)
      await invalidate()
    },
    uploadPaymentProof: async (payload: PaymentProofPayload, file: File) => {
      await adminUploadPaymentProof(applicationId, payload, file)
      await invalidate()
    },
    submit: async () => {
      await adminSubmitApplication(applicationId)
      await invalidate()
    },
  }
}
