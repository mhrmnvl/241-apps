import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import type { ExamPackageItemView } from '../types'
import { examPackageService } from '../services/examPackageService'
import {
  buildAdjustKeySchema,
  buildOverrideContent,
} from '../components/adjustKeyForm'

const EMPTY_OVERRIDES = {
  answerKey: '',
  answerKeys: '',
  answerValue: 'true' as const,
  acceptedText: '',
  essayGuide: '',
}

export function useAdjustKeyDialog(
  props: {
    packageId: string
    title?: string
    item?: ExamPackageItemView
  },
  onAdjusted: (rescoredSessions: number) => void,
) {
  const items = ref<ExamPackageItemView[]>(props.item ? [props.item] : [])
  const loadingItems = ref(!props.item)
  const loadFailed = ref(false)
  const saving = ref(false)
  const error = ref<string | null>(null)
  let active = true

  let resolveItem: () => ExamPackageItemView | null = () => props.item ?? null

  const { handleSubmit, values, setValues } = useForm({
    validationSchema: buildAdjustKeySchema(() => resolveItem()),
    initialValues: {
      questionId: props.item?.questionId ?? '',
      resolution: 'BONUS_ALL' as const,
      ...EMPTY_OVERRIDES,
      reason: '',
    },
  })

  const selectedItem = computed<ExamPackageItemView | null>(
    () =>
      props.item ??
      items.value.find((entry) => entry.questionId === values.questionId) ??
      null,
  )
  resolveItem = () => selectedItem.value

  const descriptionText = computed(() => {
    if (props.item) {
      return `Soal ${props.item.position} · ${props.item.summary || 'Tanpa ringkasan'}`
    }
    return props.title
      ? `${props.title} · Pilih soal yang ingin diralat kunci atau dijadikan bonus.`
      : 'Pilih soal yang ingin diralat kunci atau dijadikan bonus.'
  })

  watch(
    () => values.questionId,
    () => {
      setValues(EMPTY_OVERRIDES, false)
      error.value = null
    },
  )

  async function loadPackageItems() {
    if (props.item) return
    loadingItems.value = true
    loadFailed.value = false
    try {
      const pkg = await examPackageService.loadPackage(props.packageId)
      if (!active) return
      items.value = pkg?.items ?? []
      setValues({ questionId: items.value[0]?.questionId ?? '' }, false)
    } catch {
      if (!active) return
      loadFailed.value = true
    } finally {
      if (active) loadingItems.value = false
    }
  }

  onMounted(() => {
    void loadPackageItems()
  })

  onBeforeUnmount(() => {
    active = false
  })

  const submit = handleSubmit(async (form) => {
    const target = selectedItem.value
    if (!target || saving.value) return
    saving.value = true
    error.value = null
    const result = await examPackageService.adjustItemKey(
      props.packageId,
      target.questionId,
      {
        resolution: form.resolution,
        overrideContent:
          form.resolution === 'KEY_OVERRIDE'
            ? buildOverrideContent(target.type, form)
            : undefined,
        reason: form.reason,
      },
    )
    saving.value = false
    if (!result.success) {
      error.value = result.error
      return
    }
    onAdjusted(result.data.rescoredSessions)
  })

  return {
    items,
    selectedItem,
    values,
    loadingItems,
    loadFailed,
    descriptionText,
    saving,
    error,
    loadPackageItems,
    submit,
  }
}
