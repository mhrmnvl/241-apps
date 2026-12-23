import { computed, ref, watch } from 'vue'
import { toast } from 'vue-sonner'
import { useRoute, useRouter } from 'vue-router'
import { useForm } from '@mts241alikhlash/ui/form'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { isConflictError } from '@/shared/api/errorParser'
import { pageFormSchema } from '../schemas/pageSchemas'
import type { PageStatus } from '../types'
import { usePageDetailQuery, usePageMutations } from './usePages'

export function usePageForm() {
  const route = useRoute()
  const router = useRouter()

  const editId = computed(() =>
    typeof route.params.id === 'string' && route.params.id.length > 0
      ? route.params.id
      : null,
  )
  const isEdit = computed(() => Boolean(editId.value))
  const detailQuery = usePageDetailQuery(editId)
  const { createMutation, updateMutation, publishMutation, unpublishMutation } =
    usePageMutations()

  const version = ref(1)
  const status = ref<PageStatus>('DRAFT')
  const originalSlug = ref('')
  const conflictDetected = ref(false)

  const form = useForm({
    validationSchema: pageFormSchema,
    initialValues: {
      title: '',
      slug: '',
      body: '',
      metaTitle: '',
      metaDescription: '',
    },
  })

  watch(
    () => detailQuery.data.value,
    (page) => {
      if (!page) return
      version.value = page.version
      status.value = page.status
      originalSlug.value = page.slug
      conflictDetected.value = false
      form.resetForm({
        values: {
          title: page.title,
          slug: page.slug,
          body: page.body,
          metaTitle: page.metaTitle ?? '',
          metaDescription: page.metaDescription ?? '',
        },
      })
    },
    { immediate: true },
  )

  const slugChanged = computed(
    () =>
      isEdit.value &&
      Boolean(originalSlug.value) &&
      (form.values.slug ?? '').trim() !== originalSlug.value,
  )

  const busy = computed(
    () =>
      createMutation.isPending.value ||
      updateMutation.isPending.value ||
      publishMutation.isPending.value ||
      unpublishMutation.isPending.value,
  )

  async function persist(): Promise<string | null> {
    let savedId: string | null = null
    const submit = form.handleSubmit(async (values) => {
      conflictDetected.value = false
      try {
        if (editId.value) {
          const updated = await updateMutation.mutateAsync({
            id: editId.value,
            body: {
              version: version.value,
              title: values.title.trim(),
              slug: values.slug.trim() || undefined,
              body: values.body,
              metaTitle: values.metaTitle.trim() || null,
              metaDescription: values.metaDescription.trim() || null,
            },
          })
          version.value = updated.version
          status.value = updated.status
          originalSlug.value = updated.slug
          savedId = updated.id
        } else {
          const created = await createMutation.mutateAsync({
            title: values.title.trim(),
            body: values.body,
            ...(values.metaTitle.trim()
              ? { metaTitle: values.metaTitle.trim() }
              : {}),
            ...(values.metaDescription.trim()
              ? { metaDescription: values.metaDescription.trim() }
              : {}),
          })
          version.value = created.version
          status.value = created.status
          originalSlug.value = created.slug
          savedId = created.id
          await router.replace({
            name: 'admin-page-edit',
            params: { id: created.id },
          })
        }
      } catch (error: unknown) {
        if (isConflictError(error)) conflictDetected.value = true
        toast.error(readServiceError(error, 'Gagal menyimpan halaman.'))
      }
    })
    await submit()
    return savedId
  }

  async function togglePublished() {
    const isUnpublishing = status.value === 'PUBLISHED'
    const id = isUnpublishing ? editId.value : await persist()
    if (!id) return
    try {
      const mutation = isUnpublishing ? unpublishMutation : publishMutation
      const updated = await mutation.mutateAsync({
        id,
        body: { version: version.value },
      })
      version.value = updated.version
      status.value = updated.status
    } catch (error: unknown) {
      if (isConflictError(error)) conflictDetected.value = true
      if (!isUnpublishing) {
        toast.error(readServiceError(error, 'Gagal menerbitkan halaman.'))
      }
    }
  }

  return {
    isEdit,
    version,
    status,
    slugChanged,
    conflictDetected,
    detailQuery,
    values: form.values,
    setFieldValue: form.setFieldValue,
    busy,
    persist,
    togglePublished,
  }
}
