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

function normalizeSumatifTypes(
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
      sumatifTypes: [],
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
          sumatifTypes: normalizeSumatifTypes(
            setting.sumatifTypes,
            setting.sasType,
          ),
          sasType: setting.sasType,
        },
      })
    },
    { immediate: true },
  )

  const sumatifTypes = computed(() => form.values.sumatifTypes)
  const sasType = computed<AssessmentType | null>(
    () => form.values.sasType ?? null,
  )

  const isValid = computed(
    () =>
      rdmSettingSchema.safeParse({
        sumatifTypes: sumatifTypes.value,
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

  function toggleSumatif(type: AssessmentType, checked: boolean) {
    if (type === sasType.value) return
    saveError.value = null
    const next = checked
      ? [...sumatifTypes.value, type]
      : sumatifTypes.value.filter((item) => item !== type)
    form.setFieldValue(
      'sumatifTypes',
      normalizeSumatifTypes(next, sasType.value),
    )
  }

  function setSasType(type: AssessmentType) {
    saveError.value = null
    form.setFieldValue('sasType', type)
    form.setFieldValue(
      'sumatifTypes',
      normalizeSumatifTypes(sumatifTypes.value, type),
    )
  }

  const saveMutation = useMutation({
    mutationFn: (values: RdmSettingFormValues) =>
      rdmApi.updateSettings({
        sumatifTypes: [...values.sumatifTypes],
        sasType: values.sasType,
      }),
    onSuccess: (updated) => {
      queryClient.setQueryData(rdmKeys.settings(), updated)
      form.resetForm({
        values: {
          sumatifTypes: normalizeSumatifTypes(
            updated.sumatifTypes,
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
    sumatifTypes,
    sasType,
    loading: settingsQuery.isPending,
    fetching: settingsQuery.isFetching,
    saving: saveMutation.isPending,
    loadError,
    saveError,
    isValid,
    reload: () => settingsQuery.refetch(),
    toggleSumatif,
    setSasType,
    onSubmit,
  }
}
