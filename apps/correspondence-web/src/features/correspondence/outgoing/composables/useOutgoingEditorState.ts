import { computed, reactive, ref, watch } from 'vue'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { useRoute, useRouter } from 'vue-router'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { placeholdersForEntitySource } from '@/features/correspondence/templates/config/placeholders'
import type { TemplateEntitySource } from '@/features/correspondence/templates/types'
import {
  createDefaultEditorForm,
  hydrateEditorForm,
} from '../schemas/outgoingEditorHelpers'
import type { OutgoingEditorForm } from '../types'
import {
  resolvePrintLetterhead,
  resolvePrintSigner,
} from './useLetterSnapshotAssets'
import { createOutgoingEditorActions } from './useOutgoingEditorActions'
import { useOutgoingEditorData } from './useOutgoingEditorData'

export function useOutgoingEditorState() {
  const route = useRoute()
  const router = useRouter()

  const letterId = computed(() =>
    typeof route.params.id === 'string' && route.params.id.length > 0
      ? route.params.id
      : undefined,
  )
  const isNewMode = computed(() => !letterId.value)

  const form = reactive<OutgoingEditorForm>(createDefaultEditorForm())
  const formError = ref<string | null>(null)
  const pickerDegraded = ref(false)
  const initializedKey = ref<string | null>(null)

  const data = useOutgoingEditorData(
    letterId,
    computed(() => form.signerId),
  )

  const isFrozen = computed(
    () =>
      !isNewMode.value &&
      (data.letter.value?.status === 'ISSUED' ||
        data.letter.value?.status === 'VOIDED'),
  )
  const isEditable = computed(() => {
    if (isNewMode.value) return data.canCreate.value
    if (!data.letter.value || isFrozen.value) return false
    return data.canUpdate.value
  })
  const isCategoryLocked = computed(
    () => !isNewMode.value && data.letter.value?.status === 'RESERVED',
  )
  const isSaving = computed(
    () =>
      data.createMutation.isPending.value ||
      data.updateMutation.isPending.value ||
      data.issueMutation.isPending.value,
  )

  const activeCategories = computed(() =>
    data.categories.value.filter(
      (cat) => cat.isActive || cat.id === form.categoryId,
    ),
  )
  const activeTemplates = computed(() =>
    data.templates.value.filter(
      (tpl) => tpl.isActive || tpl.id === form.templateId,
    ),
  )
  const activeSigners = computed(() =>
    data.signers.value.filter(
      (item) => item.isActive || item.id === form.signerId,
    ),
  )
  const selectedTemplate = computed(
    () =>
      data.templates.value.find((tpl) => tpl.id === form.templateId) ?? null,
  )
  const selectedSigner = computed(
    () => data.signers.value.find((item) => item.id === form.signerId) ?? null,
  )
  const activeEntitySource = computed<TemplateEntitySource>(
    () => selectedTemplate.value?.entitySource ?? 'NONE',
  )
  const activePlaceholders = computed(() =>
    placeholdersForEntitySource(activeEntitySource.value),
  )
  const previewLetterhead = computed(() =>
    resolvePrintLetterhead(
      data.letter.value,
      data.setting.value,
      isFrozen.value,
    ),
  )
  const previewSigner = computed(() =>
    resolvePrintSigner(data.letter.value, selectedSigner.value, isFrozen.value),
  )

  useBreadcrumbs(() => {
    if (isNewMode.value || !data.letter.value) return null
    const trail = route.meta.breadcrumbs ?? []
    const label =
      data.letter.value.letterNumber ||
      data.letter.value.subject ||
      'Detail Surat'
    return [...trail.slice(0, -1), { title: label }]
  })

  function defaultActiveSigner() {
    return (
      data.signers.value.find((item) => item.isDefault && item.isActive) ??
      findActive(data.signers.value) ??
      undefined
    )
  }

  watch(
    () => [
      isNewMode.value,
      data.letter.value?.id,
      data.letter.value?.updatedAt,
      data.categories.value.length,
      data.setting.value?.id,
      data.signers.value.length,
    ],
    () => {
      if (isNewMode.value) {
        if (initializedKey.value !== 'new') {
          initializedKey.value = 'new'
          Object.assign(
            form,
            createDefaultEditorForm(
              activeCategories.value[0],
              data.setting.value?.defaultCity,
              defaultActiveSigner(),
            ),
          )
          formError.value = null
          pickerDegraded.value = false
          return
        }
        if (!form.categoryId && activeCategories.value[0]) {
          form.categoryId = activeCategories.value[0].id
          form.layoutType = activeCategories.value[0].defaultLayout
        }
        if (data.setting.value?.defaultCity && form.city === 'Bandung') {
          form.city = data.setting.value.defaultCity
        }
        if (!form.signerId && data.signers.value.length > 0) {
          form.signerId = defaultActiveSigner()?.id ?? null
        }
        return
      }
      const loaded = data.letter.value
      if (!loaded) return
      const key = `${loaded.id}:${loaded.updatedAt}`
      if (initializedKey.value === key) return
      initializedKey.value = key
      Object.assign(form, hydrateEditorForm(loaded, data.signers.value))
    },
    { immediate: true },
  )

  const actions = createOutgoingEditorActions({
    router,
    form,
    formError,
    letterId,
    isNewMode,
    isCategoryLocked,
    canSignDigital: data.canSignDigital,
    letter: data.letter,
    categories: data.categories,
    templates: data.templates,
    signers: data.signers,
    setting: data.setting,
    context: data.context,
    selectedSigner,
    createLetter: (payload) => data.createMutation.mutateAsync(payload),
    updateLetter: (input) => data.updateMutation.mutateAsync(input),
    issueLetter: (id) => data.issueMutation.mutateAsync(id),
    duplicateLetter: (id) => data.duplicateMutation.mutateAsync(id),
  })

  return {
    ...data,
    ...actions,
    letterId,
    isNewMode,
    form,
    formError,
    pickerDegraded,
    isFrozen,
    isEditable,
    isCategoryLocked,
    isSaving,
    activeCategories,
    activeTemplates,
    activeSigners,
    activeEntitySource,
    activePlaceholders,
    previewLetterhead,
    previewSigner,
    goBack: () => void router.push('/outgoing'),
    goPrint: () => {
      if (letterId.value) void router.push(`/outgoing/${letterId.value}/print`)
    },
  }
}
