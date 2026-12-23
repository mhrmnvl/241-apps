import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { useQueryClient } from '@tanstack/vue-query'
import { computed, onMounted, ref } from 'vue'
import type { Ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { isWaveClosed } from '@/shared/format'
import { useFormOptions } from '../../shared/composables/useFormOptions'
import { admissionKeys } from '../../shared/queryKeys'
import { applicationCompleteness } from '../domain/applicationCompleteness'
import type { ApplicationFormSource, FormApplicationRecord } from '../types'
import { useApplicationFormState } from './useApplicationFormState'
import { useApplicationStepSave } from './useApplicationStepSave'
import type { StepValidator } from './useApplicationStepSave'
import { useApplicationUploads } from './useApplicationUploads'
import { createApplicantFormSource, isNotFoundError } from './useMyApplication'

export const APPLICATION_STEPS = [
  'Data Diri',
  'Orang Tua/Wali',
  'Alamat',
  'Sekolah Asal',
  'Prestasi & Beasiswa',
  'Berkas',
  'Pembayaran',
  'Review & Kirim',
] as const

export function useApplicationFormController(
  options: {
    adminSource?: ApplicationFormSource
    adminApplicationId?: string
  },
  refs: {
    stepContent: Ref<HTMLElement | null>
    formRoot: Ref<HTMLElement | null>
    stepBodyRef: Ref<{
      validatorFor: (step: number) => StepValidator | null
    } | null>
  },
) {
  const router = useRouter()
  const route = useRoute()
  const queryClient = useQueryClient()
  const formOptions = useFormOptions()

  const isAdminForm = computed(() => Boolean(options.adminSource))
  const source: ApplicationFormSource =
    options.adminSource ??
    createApplicantFormSource(async () => {
      await queryClient.invalidateQueries({
        queryKey: admissionKeys.applicant.myApplication(),
      })
    })

  const application = ref<FormApplicationRecord | null>(null)
  const loading = ref(true)
  const loadFailed = ref(false)
  const isSubmitting = ref(false)
  const showIntro = ref(false)
  const introRequiresAgreement = ref(false)
  const { stepContent, formRoot, stepBodyRef } = refs

  const formState = useApplicationFormState()

  const editable = computed(
    () =>
      application.value?.status === 'DRAFT' ||
      application.value?.status === 'REVISION_NEEDED',
  )
  const paymentEditable = computed(
    () => editable.value || application.value?.status === 'SUBMITTED',
  )
  const waveClosed = computed(() =>
    isWaveClosed(application.value?.wave?.endDate),
  )
  const flaggedSteps = computed(() => {
    const flags: number[] = []
    if (application.value?.documents.some((d) => d.status === 'REJECTED')) {
      flags.push(5)
    }
    if (application.value?.payment?.status === 'REJECTED') flags.push(6)
    return flags
  })

  const completeness = computed(() =>
    application.value
      ? applicationCompleteness({
          personal: formState.personal.value,
          parents: formState.parents.value,
          address: formState.address.value,
          school: formState.school.value,
          achievements: formState.achievements.value,
          scholarships: formState.scholarships.value,
          lifeStatuses: formOptions.data.value?.parentLifeStatuses ?? [],
          scholarshipCategories:
            formOptions.data.value?.scholarshipCategories ?? [],
          documentTypes: application.value.documentTypes,
          documents: application.value.documents,
        })
      : [],
  )
  const canSubmit = computed(
    () => !waveClosed.value && completeness.value.every((item) => item.done),
  )

  const stepSave = useApplicationStepSave({
    totalSteps: APPLICATION_STEPS.length,
    editable,
    isSubmitting,
    application,
    stepContent,
    formRoot,
    buildStepPayload: formState.buildStepPayload,
    hydrate: formState.hydrate,
    updateStep: source.updateStep,
    validatorFor: (step) => stepBodyRef.value?.validatorFor(step) ?? null,
  })

  async function refresh(): Promise<void> {
    const data = await source.fetchApplication()
    if (data) {
      application.value = data
      formState.hydrate(data)
      stepSave.snapshotPayloads()
    }
  }

  const uploads = useApplicationUploads({
    payment: formState.payment,
    uploadDocumentReq: source.uploadDocument,
    uploadPaymentProofReq: source.uploadPaymentProof,
    refresh,
  })

  async function loadApplication(): Promise<void> {
    loading.value = true
    loadFailed.value = false
    try {
      const data = await source.fetchApplication()
      if (data) {
        application.value = data
        formState.hydrate(data)
        stepSave.snapshotPayloads()
        stepSave.currentStep.value =
          route.query.step === 'documents'
            ? 5
            : route.query.step === 'payment'
              ? 6
              : 0
        introRequiresAgreement.value =
          !isAdminForm.value && data.status === 'DRAFT' && !data.birthDate
        showIntro.value = !isAdminForm.value
      }
    } catch (err: unknown) {
      if (!isNotFoundError(err)) {
        loadFailed.value = true
        toast.error(readServiceError(err, 'Gagal memuat formulir.'))
      }
    } finally {
      loading.value = false
    }
  }

  function closeIntro(): void {
    if (introRequiresAgreement.value) {
      void router.push('/registration')
      return
    }
    showIntro.value = false
  }

  function continueIntro(): void {
    introRequiresAgreement.value = false
    showIntro.value = false
  }

  async function submitApplication(): Promise<void> {
    isSubmitting.value = true
    try {
      await source.submit()
      if (isAdminForm.value && options.adminApplicationId) {
        toast.success('Formulir pendaftar berhasil dikirim.')
        await router.push(`/admin/applicants/${options.adminApplicationId}`)
      } else {
        toast.success('Formulir berhasil dikirim! Menunggu verifikasi admin.')
        await router.push('/registration')
      }
    } catch (err: unknown) {
      toast.error(readServiceError(err, 'Gagal mengirim formulir.'))
    } finally {
      isSubmitting.value = false
    }
  }

  onMounted(() => {
    void loadApplication()
  })

  return {
    isAdminForm,
    source,
    application,
    loading,
    loadFailed,
    isSubmitting,
    showIntro,
    introRequiresAgreement,
    stepContent,
    formRoot,
    stepBodyRef,
    formState,
    editable,
    paymentEditable,
    waveClosed,
    flaggedSteps,
    completeness,
    canSubmit,
    stepSave,
    uploads,
    loadApplication,
    closeIntro,
    continueIntro,
    submitApplication,
  }
}
