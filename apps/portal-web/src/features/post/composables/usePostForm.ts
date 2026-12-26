import { computed, ref, watch } from 'vue'
import { toast } from 'vue-sonner'
import { useRoute, useRouter } from 'vue-router'
import { useForm } from '@mts241alikhlash/ui/form'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { isConflictError, parseMissingFields } from '@/shared/api/errorParser'
import { toIsoFromLocalInput, toLocalDateTimeInput } from '@/shared/format'
import {
  emptyPostFormValues,
  postDetailToFormValues,
  toCreatePostPayload,
  toUpdatePostPayload,
} from '../schemas/postFormMapper'
import { postDraftFormSchema } from '../schemas/postSchema'
import { normalizePostType, type ContentStatus } from '../types'
import { usePostDetailQuery, usePostMutations } from './usePosts'

export function usePostForm() {
  const route = useRoute()
  const router = useRouter()

  const editId = computed(() =>
    typeof route.params.id === 'string' && route.params.id.length > 0
      ? route.params.id
      : null,
  )
  const isEdit = computed(() => Boolean(editId.value))
  const detailQuery = usePostDetailQuery(editId)
  const {
    createMutation,
    updateMutation,
    publishMutation,
    unpublishMutation,
    archiveMutation,
  } = usePostMutations()

  const postType = computed(() =>
    detailQuery.data.value
      ? detailQuery.data.value.type
      : normalizePostType(route.params.type),
  )
  const version = ref(1)
  const status = ref<ContentStatus>('DRAFT')
  const coverImageUrl = ref<string | null>(null)
  const scheduleEnabled = ref(false)
  const scheduledAt = ref('')
  const missingFields = ref<string[]>([])
  const conflictDetected = ref(false)

  const form = useForm({
    validationSchema: postDraftFormSchema,
    initialValues: emptyPostFormValues(),
  })

  watch(
    () => detailQuery.data.value,
    (post) => {
      if (!post) return
      version.value = post.version
      status.value = post.status
      coverImageUrl.value = post.coverImageUrl ?? null
      scheduleEnabled.value = Boolean(post.scheduledAt)
      scheduledAt.value = toLocalDateTimeInput(post.scheduledAt)
      missingFields.value = []
      conflictDetected.value = false
      form.resetForm({ values: postDetailToFormValues(post) })
    },
    { immediate: true },
  )

  const saving = computed(
    () => createMutation.isPending.value || updateMutation.isPending.value,
  )
  const publishing = computed(() => publishMutation.isPending.value)
  const busy = computed(
    () =>
      detailQuery.isLoading.value ||
      saving.value ||
      publishing.value ||
      unpublishMutation.isPending.value ||
      archiveMutation.isPending.value,
  )

  async function persistDraft(): Promise<string | null> {
    let savedId: string | null = null
    const submit = form.handleSubmit(async (formValues) => {
      missingFields.value = []
      conflictDetected.value = false
      try {
        if (editId.value) {
          const updated = await updateMutation.mutateAsync({
            id: editId.value,
            body: toUpdatePostPayload(
              postType.value,
              version.value,
              formValues,
            ),
          })
          version.value = updated.version
          status.value = updated.status
          savedId = updated.id
        } else {
          const created = await createMutation.mutateAsync(
            toCreatePostPayload(postType.value, formValues),
          )
          version.value = created.version
          status.value = created.status
          savedId = created.id
          await router.replace({
            name: 'admin-post-edit',
            params: { id: created.id },
          })
        }
      } catch (error: unknown) {
        if (isConflictError(error)) conflictDetected.value = true
        toast.error(readServiceError(error, 'Gagal menyimpan konten.'))
      }
    })
    await submit()
    return savedId
  }

  async function handlePublish() {
    const id = await persistDraft()
    if (!id) return
    try {
      const published = await publishMutation.mutateAsync({
        id,
        body: {
          version: version.value,
          ...(scheduleEnabled.value && scheduledAt.value
            ? { scheduledAt: toIsoFromLocalInput(scheduledAt.value) }
            : {}),
        },
      })
      version.value = published.version
      status.value = published.status
    } catch (error: unknown) {
      const missing = parseMissingFields(error)
      if (missing.length > 0) {
        missingFields.value = missing
        return
      }
      if (isConflictError(error)) conflictDetected.value = true
      toast.error(readServiceError(error, 'Gagal menerbitkan konten.'))
    }
  }

  async function handleLifecycle(action: 'unpublish' | 'archive') {
    if (!editId.value) return
    try {
      const mutation =
        action === 'unpublish' ? unpublishMutation : archiveMutation
      const updated = await mutation.mutateAsync({
        id: editId.value,
        body: { version: version.value },
      })
      version.value = updated.version
      status.value = updated.status
    } catch (error: unknown) {
      if (isConflictError(error)) conflictDetected.value = true
    }
  }

  return {
    isEdit,
    postType,
    status,
    coverImageUrl,
    scheduleEnabled,
    scheduledAt,
    missingFields,
    conflictDetected,
    detailQuery,
    values: form.values,
    setFieldValue: form.setFieldValue,
    saving,
    publishing,
    busy,
    persistDraft,
    handlePublish,
    handleLifecycle,
  }
}
