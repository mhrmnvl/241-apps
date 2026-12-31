import { computed, ref, shallowRef, watch } from 'vue'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { isConflictError } from '@/shared/api/errorParser'
import { schoolProfileFormSchema } from '../schemas/schoolProfileFormSchema'
import { toDraftPayload, toFormValues } from '../schemas/schoolProfileMappers'
import type {
  AdminSchoolProfile,
  SchoolProfileFormValues,
  SchoolProfileTab,
} from '../types'
import { emptyProfile } from '../utils/emptyProfile'
import { tabForErrorPath } from '../utils/profileParts'
import { createProfileArrayHelpers } from './createProfileArrayHelpers'
import {
  activeEditorial,
  useSchoolProfileAdminQuery,
  useSchoolProfileMutations,
} from './useSchoolProfileAdmin'

export function useSchoolProfileForm() {
  const { can } = useRoleGuard()
  const canUpdate = computed(() => can('portal-settings.update'))

  const profileQuery = useSchoolProfileAdminQuery()
  const { saveDraftMutation, publishMutation, discardMutation } =
    useSchoolProfileMutations()

  const activeTab = ref<SchoolProfileTab>('hero')
  const uploadedUrls = ref<Record<string, string>>({})
  const seen = shallowRef<AdminSchoolProfile | null>(null)
  const isOutdated = ref(false)
  const confirmOpen = ref(false)
  const confirmAction = ref<'publish' | 'discard'>('publish')

  const form = useForm<SchoolProfileFormValues>({
    validationSchema: toTypedSchema(schoolProfileFormSchema),
    keepValuesOnUnmount: true,
    initialValues: emptyProfile(),
  })

  function load(profile: AdminSchoolProfile) {
    seen.value = profile
    isOutdated.value = false
    form.resetForm({ values: toFormValues(activeEditorial(profile)) })
  }

  watch(
    () => profileQuery.data.value,
    (data) => {
      const keepsTyping = seen.value !== null && form.meta.value.dirty
      if (data && !keepsTyping) load(data)
    },
    { immediate: true },
  )

  async function loadNewest() {
    const { data, isSuccess } = await profileQuery.refetch()
    if (data && isSuccess) load(data)
    else toast.error('Versi terbaru belum bisa dimuat. Coba lagi.')
  }

  async function onRefused(error: Error) {
    if (!isConflictError(error)) return null
    if (form.meta.value.dirty) isOutdated.value = true
    else await loadNewest()
    return null
  }

  const busy = computed(
    () =>
      saveDraftMutation.isPending.value ||
      publishMutation.isPending.value ||
      discardMutation.isPending.value,
  )

  const saveDraft = form.handleSubmit(
    async (formValues) => {
      if (!canUpdate.value || !seen.value) return
      const updated = await saveDraftMutation
        .mutateAsync({
          editorial: toDraftPayload(formValues),
          seen: seen.value,
        })
        .catch(onRefused)
      if (updated) load(updated)
    },
    (validation) => {
      const firstPath = Object.keys(validation.errors)[0]
      if (firstPath) activeTab.value = tabForErrorPath(firstPath)
      toast.error('Periksa kembali isian yang belum lengkap.')
    },
  )

  function askConfirm(action: 'publish' | 'discard') {
    if (action === 'publish' && form.meta.value.dirty) return
    confirmAction.value = action
    confirmOpen.value = true
  }

  async function runConfirm(action: 'publish' | 'discard') {
    const blocked = action === 'publish' && form.meta.value.dirty
    if (!canUpdate.value || blocked || !seen.value) {
      confirmOpen.value = false
      return
    }
    const updated = await (
      action === 'publish'
        ? publishMutation.mutateAsync(seen.value)
        : discardMutation.mutateAsync(seen.value)
    ).catch(onRefused)
    confirmOpen.value = false
    if (updated) load(updated)
  }

  function fillBuiltIn() {
    const profile = profileQuery.data.value
    if (!profile || !canUpdate.value) return
    const { hero, about, highlights, gravityPills } = toFormValues(
      profile.defaults,
    )
    form.setValues({ hero, about, highlights, gravityPills }, true)
  }

  function onUploaded(payload: { id: string; url: string }) {
    uploadedUrls.value = { ...uploadedUrls.value, [payload.id]: payload.url }
  }

  const arrayHelpers = createProfileArrayHelpers(
    form.values,
    form.setFieldValue,
  )

  return {
    isOutdated,
    loadNewest,
    canUpdate,
    profileQuery,
    busy,
    activeTab,
    uploadedUrls,
    confirmOpen,
    confirmAction,
    form,
    saveDraft,
    askConfirm,
    runConfirm,
    fillBuiltIn,
    onUploaded,
    arrayHelpers,
  }
}
