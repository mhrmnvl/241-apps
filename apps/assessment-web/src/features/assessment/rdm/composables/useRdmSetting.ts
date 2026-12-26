import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import {
  ASSESSMENT_TYPES,
  type AssessmentType,
} from '@/features/assessment/assessment-item'
import { rdmApi } from '../api/rdmApi'
import { rdmKeys } from '../queryKeys'
import {
  rdmSettingSchema,
  type RdmSettingFormValues,
} from '../schemas/rdmSettingSchema'

function normalizeSummativeTypes(
  types: AssessmentType[],
  sasType: AssessmentType | null,
): AssessmentType[] {
  const unique = new Set(types)
  if (sasType) unique.delete(sasType)
  return ASSESSMENT_TYPES.filter((type) => unique.has(type))
}

export function useRdmSetting() {
  const queryClient = useQueryClient()
  const saveError = ref<string | null>(null)

  const form = useForm<RdmSettingFormValues>({
    validationSchema: toTypedSchema(rdmSettingSchema),
    initialValues: {
      summativeTypes: [],
      sasType: 'FINAL',
    },
  })

  const settingsQuery = useQuery({
    queryKey: rdmKeys.settings(),
    queryFn: () => rdmApi.getSettings(),
  })

  watch(
    () => settingsQuery.data.value,
    (setting) => {
      if (!setting) return
      form.resetForm({
        values: {
          summativeTypes: normalizeSummativeTypes(
            setting.summativeTypes,
            setting.sasType,
          ),
          sasType: setting.sasType,
        },
      })
    },
    { immediate: true },
  )

  const summativeTypes = computed(() => form.values.summativeTypes)
  const sasType = computed<AssessmentType | null>(
    () => form.values.sasType ?? null,
  )

  const isValid = computed(
    () =>
      rdmSettingSchema.safeParse({
        summativeTypes: summativeTypes.value,
        sasType: sasType.value,
      }).success,
  )

  const loadError = computed(() =>
    settingsQuery.error.value
      ? readServiceError(
          settingsQuery.error.value,
          'Gagal memuat pengaturan RDM.',
        )
      : null,
  )

  function toggleSummative(type: AssessmentType, checked: boolean) {
    if (type === sasType.value) return
    saveError.value = null
    const next = checked
      ? [...summativeTypes.value, type]
      : summativeTypes.value.filter((item) => item !== type)
    form.setFieldValue(
      'summativeTypes',
      normalizeSummativeTypes(next, sasType.value),
    )
  }

  function setSasType(type: AssessmentType) {
    saveError.value = null
    form.setFieldValue('sasType', type)
    form.setFieldValue(
      'summativeTypes',
      normalizeSummativeTypes(summativeTypes.value, type),
    )
  }

  const saveMutation = useMutation({
    mutationFn: (values: RdmSettingFormValues) =>
      rdmApi.updateSettings({
        summativeTypes: [...values.summativeTypes],
        sasType: values.sasType,
      }),
    onSuccess: (updated) => {
      queryClient.setQueryData(rdmKeys.settings(), updated)
      form.resetForm({
        values: {
          summativeTypes: normalizeSummativeTypes(
            updated.summativeTypes,
            updated.sasType,
          ),
          sasType: updated.sasType,
        },
      })
      saveError.value = null
      toast.success('Pengaturan RDM berhasil disimpan.')
    },
    onError: (err) => {
      saveError.value = readServiceError(err, 'Gagal menyimpan pengaturan RDM.')
    },
  })

  const onSubmit = form.handleSubmit(async (values) => {
    if (saveMutation.isPending.value) return
    saveError.value = null
    await saveMutation.mutateAsync(values)
  })

  return {
    assessmentTypes: ASSESSMENT_TYPES,
    summativeTypes,
    sasType,
    loading: settingsQuery.isPending,
    fetching: settingsQuery.isFetching,
    saving: saveMutation.isPending,
    loadError,
    saveError,
    isValid,
    reload: () => settingsQuery.refetch(),
    toggleSummative,
    setSasType,
    onSubmit,
  }
}
