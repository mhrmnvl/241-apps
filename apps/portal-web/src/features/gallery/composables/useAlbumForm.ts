import { computed, ref, watch } from 'vue'
import { toast } from 'vue-sonner'
import { useRoute, useRouter } from 'vue-router'
import { useForm } from '@mts241alikhlash/ui/form'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { isConflictError, parseMissingFields } from '@/shared/api/errorParser'
import { albumFormSchema } from '../schemas/gallerySchema'
import type { AlbumStatus, GalleryPhotoAdmin } from '../types'
import { useAlbumPhotoActions } from './useAlbumPhotoActions'
import { useAlbumDetailQuery, useGalleryMutations } from './useGallery'

export function useAlbumForm() {
  const route = useRoute()
  const router = useRouter()

  const editId = computed(() =>
    typeof route.params.id === 'string' && route.params.id.length > 0
      ? route.params.id
      : null,
  )
  const isEdit = computed(() => Boolean(editId.value))
  const detailQuery = useAlbumDetailQuery(editId)
  const mutations = useGalleryMutations()

  const version = ref(1)
  const status = ref<AlbumStatus>('DRAFT')
  const photos = ref<GalleryPhotoAdmin[]>([])
  const conflictDetected = ref(false)
  const missingPhotosWarning = ref(false)
  const libraryOpen = ref(false)
  const hydratedFormKey = ref('')

  const form = useForm({
    validationSchema: albumFormSchema,
    initialValues: { title: '', eventDate: '', description: '' },
  })

  watch(
    () => detailQuery.data.value,
    (album) => {
      if (!album) return
      version.value = album.version
      status.value = album.status
      photos.value = album.photos
        .map((photo) => ({ ...photo }))
        .sort((a, b) => a.displayOrder - b.displayOrder)
      conflictDetected.value = false
      missingPhotosWarning.value = false
      const nextKey = `${album.id}:${album.version}`
      if (hydratedFormKey.value !== nextKey) {
        hydratedFormKey.value = nextKey
        form.resetForm({
          values: {
            title: album.title,
            eventDate: album.eventDate.slice(0, 10),
            description: album.description ?? '',
          },
        })
      }
    },
    { immediate: true },
  )

  const busy = computed(
    () =>
      mutations.createMutation.isPending.value ||
      mutations.updateMutation.isPending.value ||
      mutations.addPhotoMutation.isPending.value ||
      mutations.updatePhotoMutation.isPending.value ||
      mutations.reorderPhotosMutation.isPending.value ||
      mutations.removePhotoMutation.isPending.value ||
      mutations.publishMutation.isPending.value ||
      mutations.unpublishMutation.isPending.value,
  )

  async function persistAlbum(): Promise<string | null> {
    let savedId: string | null = null
    const submit = form.handleSubmit(async (values) => {
      conflictDetected.value = false
      try {
        if (editId.value) {
          const updated = await mutations.updateMutation.mutateAsync({
            id: editId.value,
            body: {
              version: version.value,
              title: values.title.trim(),
              eventDate: values.eventDate,
              description: values.description.trim() || null,
            },
          })
          version.value = updated.version
          status.value = updated.status
          savedId = updated.id
        } else {
          const created = await mutations.createMutation.mutateAsync({
            title: values.title.trim(),
            eventDate: values.eventDate,
            ...(values.description.trim()
              ? { description: values.description.trim() }
              : {}),
          })
          version.value = created.version
          status.value = created.status
          savedId = created.id
          await router.replace({
            name: 'admin-album-edit',
            params: { id: created.id },
          })
        }
      } catch (error: unknown) {
        if (isConflictError(error)) conflictDetected.value = true
        toast.error(readServiceError(error, 'Gagal menyimpan album.'))
      }
    })
    await submit()
    return savedId
  }

  const photoActions = useAlbumPhotoActions({
    editId,
    photos,
    missingPhotosWarning,
    libraryOpen,
    persistAlbum,
    mutations,
  })

  async function handlePublish() {
    missingPhotosWarning.value = false
    const id = await persistAlbum()
    if (!id) return
    try {
      const published = await mutations.publishMutation.mutateAsync({
        id,
        body: { version: version.value },
      })
      version.value = published.version
      status.value = published.status
    } catch (error: unknown) {
      if (parseMissingFields(error).includes('photos')) {
        missingPhotosWarning.value = true
        return
      }
      if (isConflictError(error)) conflictDetected.value = true
      toast.error(readServiceError(error, 'Gagal menerbitkan album.'))
    }
  }

  async function handleUnpublish() {
    if (!editId.value) return
    try {
      const updated = await mutations.unpublishMutation.mutateAsync({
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
    status,
    photos,
    conflictDetected,
    missingPhotosWarning,
    libraryOpen,
    detailQuery,
    values: form.values,
    setFieldValue: form.setFieldValue,
    busy,
    persistAlbum,
    handlePublish,
    handleUnpublish,
    ...photoActions,
  }
}
