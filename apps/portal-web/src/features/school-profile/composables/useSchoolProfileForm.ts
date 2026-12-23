import { computed, ref, watch } from 'vue'
import { onBeforeRouteLeave } from 'vue-router'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import {
  schoolProfileFormSchema,
  tabForErrorPath,
} from '../schemas/schoolProfileFormSchema'
import { toDraftPayload, toFormValues } from '../schemas/schoolProfileMappers'
import type { SchoolProfileFormValues, SchoolProfileTab } from '../types'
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
  const confirmOpen = ref(false)
  const confirmAction = ref<'publish' | 'discard'>('publish')

  const form = useForm<SchoolProfileFormValues>({
    validationSchema: toTypedSchema(schoolProfileFormSchema),
    keepValuesOnUnmount: true,
    initialValues: {
      hero: {
        headline: '',
        description: '',
        primaryCtaLabel: '',
        primaryCtaUrl: '',
        slides: [],
      },
      about: {
        principalGreetingTitle: '',
        principalGreetingBody: '',
        principalPhotoFileId: null,
        history: '',
        vision: '',
        missions: [],
        accreditation: { grade: '', certificateNumber: '', year: '' },
        serviceHours: '',
      },
      highlights: [],
      gravityPills: [],
    },
  })

  watch(
    () => profileQuery.data.value,
    (data) => {
      if (data) {
        form.resetForm({ values: toFormValues(activeEditorial(data)) })
      }
    },
    { immediate: true },
  )

  const busy = computed(
    () =>
      saveDraftMutation.isPending.value ||
      publishMutation.isPending.value ||
      discardMutation.isPending.value,
  )

  const saveDraft = form.handleSubmit(
    async (formValues) => {
      if (!canUpdate.value) return
      const updated = await saveDraftMutation
        .mutateAsync(toDraftPayload(formValues))
        .catch(() => null)
      if (updated) {
        form.resetForm({ values: toFormValues(activeEditorial(updated)) })
      }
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
    if (!canUpdate.value || blocked) {
      confirmOpen.value = false
      return
    }
    const updated = await (
      action === 'publish'
        ? publishMutation.mutateAsync()
        : discardMutation.mutateAsync()
    ).catch(() => null)
    confirmOpen.value = false
    if (updated) {
      form.resetForm({ values: toFormValues(activeEditorial(updated)) })
    }
  }

  function fillBuiltIn() {
    const profile = profileQuery.data.value
    if (!profile || !canUpdate.value) return
    form.setValues(toFormValues(profile.defaults), true)
  }

  function onUploaded(payload: { id: string; url: string }) {
    uploadedUrls.value = { ...uploadedUrls.value, [payload.id]: payload.url }
  }

  const arrayHelpers = createProfileArrayHelpers(
    form.values,
    form.setFieldValue,
  )

  onBeforeRouteLeave(() => {
    if (!form.meta.value.dirty) return true
    if (typeof window.confirm !== 'function') return true
    return window.confirm(
      'Ada perubahan yang belum disimpan. Tinggalkan halaman ini?',
    )
  })

  return {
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
