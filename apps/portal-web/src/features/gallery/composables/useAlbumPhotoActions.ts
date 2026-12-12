import type { ComputedRef, Ref } from 'vue'
import {
  rememberDraftMediaPreview,
  type MediaSelection,
} from '@/features/media'
import type { GalleryPhotoAdmin } from '../types'
import type { useGalleryMutations } from './useGallery'

export interface AlbumPhotoActionDeps {
  editId: ComputedRef<string | null>
  photos: Ref<GalleryPhotoAdmin[]>
  missingPhotosWarning: Ref<boolean>
  libraryOpen: Ref<boolean>
  persistAlbum: () => Promise<string | null>
  mutations: Pick<
    ReturnType<typeof useGalleryMutations>,
    | 'addPhotoMutation'
    | 'updatePhotoMutation'
    | 'reorderPhotosMutation'
    | 'removePhotoMutation'
  >
}

export function useAlbumPhotoActions(deps: AlbumPhotoActionDeps) {
  async function openAddPhoto() {
    if (!deps.editId.value) {
      const createdId = await deps.persistAlbum()
      if (!createdId) return
    }
    deps.libraryOpen.value = true
  }

  async function handleSelectPhoto(selection: MediaSelection) {
    if (!deps.editId.value) return
    rememberDraftMediaPreview(selection.fileId, selection.previewUrl)
    try {
      const added = await deps.mutations.addPhotoMutation.mutateAsync({
        id: deps.editId.value,
        body: {
          fileId: selection.fileId,
          altText: selection.altText,
          ...(selection.caption ? { caption: selection.caption } : {}),
        },
      })
      deps.photos.value = [...deps.photos.value, { ...added }]
      deps.missingPhotosWarning.value = false
    } catch {
      return
    }
  }

  async function handleSaveCaption(
    photo: GalleryPhotoAdmin,
    caption: string,
    rollback: () => void,
  ) {
    if (!deps.editId.value) return
    const previous = deps.photos.value
    deps.photos.value = previous.map((item) =>
      item.id === photo.id ? { ...item, caption: caption || null } : item,
    )
    try {
      await deps.mutations.updatePhotoMutation.mutateAsync({
        id: deps.editId.value,
        photoId: photo.id,
        body: { caption: caption || null },
      })
    } catch {
      deps.photos.value = previous
      rollback()
    }
  }

  async function handleMovePhoto(photoId: string, delta: -1 | 1) {
    if (!deps.editId.value) return
    const index = deps.photos.value.findIndex((p) => p.id === photoId)
    const target = index + delta
    if (index < 0 || target < 0 || target >= deps.photos.value.length) return
    const previous = [...deps.photos.value]
    const next = [...deps.photos.value]
    const moved = next[index]
    const swapped = next[target]
    if (!moved || !swapped) return
    next[index] = swapped
    next[target] = moved
    deps.photos.value = next
    try {
      await deps.mutations.reorderPhotosMutation.mutateAsync({
        id: deps.editId.value,
        photoIds: next.map((p) => p.id),
      })
    } catch {
      deps.photos.value = previous
    }
  }

  async function handleRemovePhoto(photoId: string) {
    if (!deps.editId.value) return
    try {
      await deps.mutations.removePhotoMutation.mutateAsync({
        id: deps.editId.value,
        photoId,
      })
      deps.photos.value = deps.photos.value.filter((p) => p.id !== photoId)
    } catch {
      return
    }
  }

  return {
    openAddPhoto,
    handleSelectPhoto,
    handleSaveCaption,
    handleMovePhoto,
    handleRemovePhoto,
  }
}
