import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, nextTick, reactive, ref } from 'vue'
import type { ComputedRef, Ref } from 'vue'
import { toast } from 'vue-sonner'
import type {
  ApplicationDetailDto,
  FormApplicationRecord,
  UpdateMyApplicationRequest,
} from '../types'

export interface StepValidator {
  validate: () => Promise<{ valid: boolean }>
}

export interface UseApplicationStepSaveOptions {
  totalSteps: number
  editable: ComputedRef<boolean>
  isSubmitting: Ref<boolean>
  application: Ref<FormApplicationRecord | null>
  stepContent: Ref<HTMLElement | null>
  formRoot: Ref<HTMLElement | null>
  buildStepPayload: (step: number) => UpdateMyApplicationRequest | null
  hydrate: (app: FormApplicationRecord) => void
  updateStep: (
    payload: UpdateMyApplicationRequest,
  ) => Promise<ApplicationDetailDto>
  validatorFor: (step: number) => StepValidator | null
}

export function useApplicationStepSave(options: UseApplicationStepSaveOptions) {
  const currentStep = ref(0)
  const isSaving = ref(false)
  const savePending = ref(false)
  const saveFailed = ref(false)
  const savedPayloads = reactive(new Map<number, string>())

  function snapshotPayloads(): void {
    for (let index = 0; index <= 4; index += 1) {
      savedPayloads.set(index, JSON.stringify(options.buildStepPayload(index)))
    }
  }

  const saveMessage = computed(() => {
    if (
      !options.editable.value ||
      !options.buildStepPayload(currentStep.value)
    ) {
      return null
    }
    if (savePending.value) return 'Menyimpan…'
    if (saveFailed.value) return 'Gagal menyimpan. Coba lagi.'
    return null
  })

  async function saveStep(): Promise<boolean> {
    if (!options.editable.value) return true
    const payload = options.buildStepPayload(currentStep.value)
    if (!payload) return true
    if (savedPayloads.get(currentStep.value) === JSON.stringify(payload)) {
      return true
    }

    savePending.value = true
    saveFailed.value = false
    try {
      const updated = await options.updateStep(payload)
      if (options.application.value) {
        options.application.value = {
          ...options.application.value,
          ...updated,
        }
        options.hydrate(options.application.value)
      }
      savedPayloads.set(
        currentStep.value,
        JSON.stringify(options.buildStepPayload(currentStep.value)),
      )
      return true
    } catch (err: unknown) {
      saveFailed.value = true
      toast.error(readServiceError(err, 'Gagal menyimpan formulir.'))
      return false
    } finally {
      savePending.value = false
    }
  }

  async function goToStep(index: number): Promise<void> {
    if (
      index === currentStep.value ||
      index < 0 ||
      index >= options.totalSteps ||
      isSaving.value ||
      options.isSubmitting.value
    ) {
      return
    }

    isSaving.value = true
    try {
      if (options.editable.value && index > currentStep.value) {
        const validator = options.validatorFor(currentStep.value)
        if (validator) {
          const { valid } = await validator.validate()
          if (!valid) {
            await nextTick()
            const target =
              options.stepContent.value?.querySelector<HTMLElement>(
                '[aria-invalid="true"], .ff-error input, .ff-error button, .ff-error textarea',
              )
            target?.focus({ preventScroll: true })
            return
          }
        }
      }
      if (await saveStep()) {
        saveFailed.value = false
        currentStep.value = index
        await nextTick()
        if (
          options.formRoot.value &&
          options.formRoot.value.getBoundingClientRect().top < 0
        ) {
          options.formRoot.value.scrollIntoView({
            block: 'start',
            behavior: 'auto',
          })
        }
      }
    } finally {
      isSaving.value = false
    }
  }

  return {
    currentStep,
    isSaving,
    savePending,
    saveFailed,
    saveMessage,
    snapshotPayloads,
    saveStep,
    goToStep,
    nextStep: () => goToStep(currentStep.value + 1),
    previousStep: () => goToStep(currentStep.value - 1),
  }
}
