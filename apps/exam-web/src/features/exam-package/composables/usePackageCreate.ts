import { computed, ref, watch } from 'vue'
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import { useExamBankStore } from '@/features/exam-bank/stores/examBankStore'
import { examPackageService } from '../services/examPackageService'

const packageCreateSchema = z.object({
  title: z
    .string()
    .trim()
    .min(1, 'Judul wajib diisi.')
    .max(200, 'Judul maksimal 200 karakter.'),
  subjectId: z.string().min(1, 'Mata pelajaran wajib dipilih.'),
  gradeId: z.string().min(1, 'Tingkat wajib dipilih.'),
})

export function usePackageCreate(defaultSubjectId?: string) {
  const store = useExamBankStore()
  const error = ref<string | null>(null)

  const { handleSubmit, values, setFieldValue, errors, isSubmitting } = useForm(
    {
      validationSchema: toTypedSchema(packageCreateSchema),
      initialValues: {
        title: '',
        subjectId: defaultSubjectId ?? '',
        gradeId: '',
      },
    },
  )

  const subjectOptions = computed(() => store.subjectOptions)
  const gradeOptions = computed(() =>
    store.gradeOptionsFor(values.subjectId ? values.subjectId : null),
  )

  watch(
    subjectOptions,
    (options) => {
      if (
        defaultSubjectId &&
        !values.subjectId &&
        options.some((o) => o.id === defaultSubjectId)
      ) {
        setFieldValue('subjectId', defaultSubjectId, false)
        return
      }
      if (!values.subjectId && options.length === 1) {
        setFieldValue('subjectId', options[0].id, false)
      }
    },
    { immediate: true, flush: 'sync' },
  )

  watch(
    gradeOptions,
    (options) => {
      if (!options.some((option) => option.id === values.gradeId)) {
        setFieldValue(
          'gradeId',
          options.length === 1 ? options[0].id : '',
          false,
        )
      }
    },
    { immediate: true, flush: 'sync' },
  )

  async function submit(event?: Event): Promise<string | null | undefined> {
    let outcome: string | null | undefined
    await handleSubmit(async (form) => {
      error.value = null
      const result = await examPackageService.create(form)
      if (!result.success) {
        error.value = result.error
        outcome = null
        return
      }
      outcome = result.data.id
    })(event)
    return outcome
  }

  return {
    values,
    setFieldValue,
    errors,
    subjectOptions,
    gradeOptions,
    saving: isSubmitting,
    error,
    submit,
  }
}
