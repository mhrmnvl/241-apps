import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
import { useMutation, useQuery } from '@tanstack/vue-query'
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { rdmApi } from '../api/rdmApi'
import { rdmKeys } from '../queryKeys'
import {
  buildRdmFillSchema,
  RDM_MAX_SUMMATIVE_ITEMS,
  validateRdmTemplateFile,
  type RdmFillFormValues,
} from '../schemas/rdmFillSchema'
import type { RdmFillResponseDto, RdmKind } from '../types'
import { saveBase64Xlsx } from '../utils/rdmDownload'

export { RDM_MAX_SUMMATIVE_ITEMS }

export function useRdmFill(
  teachingAssignmentId: () => string,
  isOpen: () => boolean,
  fixedKind?: () => RdmKind | undefined,
) {
  const selectedFile = ref<File | null>(null)
  const fileError = ref<string | null>(null)
  const limitError = ref<string | null>(null)
  const error = ref<string | null>(null)
  const result = ref<RdmFillResponseDto | null>(null)

  const candidatesQuery = useQuery({
    queryKey: computed(() => rdmKeys.candidates(teachingAssignmentId())),
    queryFn: () => rdmApi.getCandidates(teachingAssignmentId()),
    enabled: computed(() => isOpen() && teachingAssignmentId().length > 0),
  })

  const summativeCandidates = computed(
    () => candidatesQuery.data.value?.summative ?? [],
  )
  const sasCandidates = computed(() => candidatesQuery.data.value?.sas ?? [])

  const form = useForm<RdmFillFormValues>({
    validationSchema: toTypedSchema(
      buildRdmFillSchema(() => sasCandidates.value.length),
    ),
    initialValues: {
      templateKind: fixedKind?.() ?? 'summative',
      itemIds: [],
    },
  })

  watch(
    () => candidatesQuery.data.value,
    (data) => {
      if (!data) return
      const nextIds =
        data.summative.length <= RDM_MAX_SUMMATIVE_ITEMS
          ? data.summative.map((item) => item.id)
          : []
      form.setValues(
        {
          templateKind: fixedKind?.() ?? form.values.templateKind,
          itemIds: nextIds,
        },
        false,
      )
      limitError.value = null
    },
    { immediate: true },
  )

  watch(
    () => candidatesQuery.error.value,
    (err) => {
      if (err) {
        error.value = readServiceError(
          err,
          'Gagal memuat daftar penilaian RDM.',
        )
      }
    },
  )

  const templateKind = computed(() => form.values.templateKind)
  const selectedIds = computed(() => form.values.itemIds)
  const selectionError = computed(
    () => limitError.value ?? form.errors.value.itemIds ?? null,
  )

  function setFile(file: File | null) {
    selectedFile.value = file
    fileError.value = file ? validateRdmTemplateFile(file) : null
    limitError.value = null
    error.value = null
    result.value = null
    if (file && !fixedKind?.()) {
      form.setFieldValue(
        'templateKind',
        /\bsas\b/i.test(file.name) ? 'sas' : 'summative',
        false,
      )
    }
  }

  function setTemplateKind(kind: RdmKind) {
    form.setFieldValue('templateKind', kind, false)
    limitError.value = null
    error.value = null
  }

  function toggleItem(id: string) {
    limitError.value = null
    const current = selectedIds.value
    if (current.includes(id)) {
      form.setFieldValue(
        'itemIds',
        current.filter((itemId) => itemId !== id),
      )
      return
    }
    if (current.length >= RDM_MAX_SUMMATIVE_ITEMS) {
      limitError.value = `Maksimal ${RDM_MAX_SUMMATIVE_ITEMS} penilaian per file RDM`
      return
    }
    form.setFieldValue('itemIds', [...current, id])
  }

  function clearSelection() {
    limitError.value = null
    form.setFieldValue('itemIds', [], true)
  }

  const fillMutation = useMutation({
    mutationFn: async (values: RdmFillFormValues) => {
      const file = selectedFile.value
      const assignmentId = teachingAssignmentId()
      if (!file || !assignmentId) return null
      const sasFirst = sasCandidates.value[0]
      const itemIds =
        values.templateKind === 'summative'
          ? values.itemIds
          : sasCandidates.value.length === 1 && sasFirst
            ? [sasFirst.id]
            : []
      const res = await rdmApi.fillTemplate({
        teachingAssignmentId: assignmentId,
        file,
        itemIds,
      })
      saveBase64Xlsx(res.fileBase64, res.fileName)
      return res
    },
    onSuccess: (res) => {
      if (res) result.value = res
    },
    onError: (err) => {
      error.value = readServiceError(err, 'Gagal mengisi template RDM.')
    },
  })

  const runSubmit = form.handleSubmit(async (values) => {
    if (fillMutation.isPending.value) return
    error.value = null
    await fillMutation.mutateAsync(values)
  })

  async function onSubmit(event?: Event) {
    event?.preventDefault()
    const nextFileErr = validateRdmTemplateFile(selectedFile.value)
    fileError.value = nextFileErr
    if (nextFileErr) return
    await runSubmit(event)
  }

  function reset() {
    selectedFile.value = null
    fileError.value = null
    limitError.value = null
    error.value = null
    result.value = null
    const data = candidatesQuery.data.value
    const nextIds =
      data && data.summative.length <= RDM_MAX_SUMMATIVE_ITEMS
        ? data.summative.map((item) => item.id)
        : []
    form.resetForm({
      values: {
        templateKind: fixedKind?.() ?? 'summative',
        itemIds: nextIds,
      },
    })
  }

  return {
    summativeCandidates,
    sasCandidates,
    loadingCandidates: candidatesQuery.isPending,
    templateKind,
    selectedIds,
    selectedFile,
    isSubmitting: fillMutation.isPending,
    error,
    fileError,
    selectionError,
    result,
    setFile,
    setTemplateKind,
    toggleItem,
    clearSelection,
    onSubmit,
    reset,
    refetchCandidates: () => candidatesQuery.refetch(),
  }
}
