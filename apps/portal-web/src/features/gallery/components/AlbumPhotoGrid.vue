<script setup lang="ts">
import { ref, watch } from 'vue'
import { ChevronLeft, ChevronRight, ImagePlus, Trash2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { Input } from '@mts241alikhlash/ui/input'
import { useDraftMediaPreviews } from '@/features/media'
import type { GalleryPhotoAdmin } from '../types'

const props = defineProps<{
  photos: GalleryPhotoAdmin[]
  isPublished: boolean
  busy: boolean
}>()

const emit = defineEmits<{
  addClick: []
  move: [photoId: string, delta: -1 | 1]
  saveCaption: [photo: GalleryPhotoAdmin, caption: string, rollback: () => void]
  remove: [photoId: string]
}>()

const { resolveMediaPreview } = useDraftMediaPreviews()
const drafts = ref<Record<string, string>>({})

watch(
  () => props.photos,
  (list) => {
    const next: Record<string, string> = {}
    for (const photo of list) {
      next[photo.id] = photo.caption ?? ''
    }
    drafts.value = next
  },
  { immediate: true, deep: true },
)

function photoSrc(photo: GalleryPhotoAdmin): string {
  if (props.isPublished) return photo.imageUrl
  return resolveMediaPreview(photo.fileId, photo.imageUrl)
}

function handleBlur(photo: GalleryPhotoAdmin) {
  const next = (drafts.value[photo.id] ?? '').trim()
  const prev = (photo.caption ?? '').trim()
  if (next === prev) return
  const original = photo.caption ?? ''
  emit('saveCaption', photo, next, () => {
    drafts.value = { ...drafts.value, [photo.id]: original }
  })
}
</script>

<template>
  <div class="space-y-4">
    <div class="flex items-center justify-between">
      <h2 class="text-sm font-semibold">
        Foto dalam Album ({{ photos.length }})
      </h2>
      <Button
        type="button"
        variant="outline"
        size="sm"
        :disabled="busy"
        @click="emit('addClick')"
      >
        <ImagePlus class="size-4" />
        Tambah Foto
      </Button>
    </div>

    <div
      v-if="photos.length === 0"
      class="rounded-md border border-dashed p-6 text-center text-sm text-muted-foreground"
    >
      Belum ada foto. Tambahkan minimal satu foto sebelum album dapat
      diterbitkan.
    </div>

    <div
      v-else
      class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3"
    >
      <div
        v-for="(photo, index) in photos"
        :key="photo.id"
        class="space-y-2 rounded-md border p-3"
      >
        <img
          :src="photoSrc(photo)"
          :alt="photo.altText"
          class="aspect-[4/3] w-full rounded bg-muted object-cover"
        />

        <Input
          :model-value="drafts[photo.id] ?? ''"
          :data-testid="`photo-caption-${photo.id}`"
          placeholder="Keterangan foto (opsional)"
          :disabled="busy"
          @update:model-value="
            drafts = { ...drafts, [photo.id]: String($event ?? '') }
          "
          @blur="handleBlur(photo)"
        />

        <div class="flex items-center justify-between gap-1">
          <div class="flex items-center gap-1">
            <Button
              type="button"
              variant="outline"
              size="icon"
              :data-testid="`photo-move-left-${photo.id}`"
              :disabled="busy || index === 0"
              aria-label="Geser ke kiri"
              @click="emit('move', photo.id, -1)"
            >
              <ChevronLeft class="size-4" />
            </Button>
            <Button
              type="button"
              variant="outline"
              size="icon"
              :data-testid="`photo-move-right-${photo.id}`"
              :disabled="busy || index === photos.length - 1"
              aria-label="Geser ke kanan"
              @click="emit('move', photo.id, 1)"
            >
              <ChevronRight class="size-4" />
            </Button>
          </div>
          <Button
            type="button"
            variant="outline"
            size="icon"
            :disabled="busy"
            aria-label="Hapus foto"
            @click="emit('remove', photo.id)"
          >
            <Trash2 class="size-4 text-destructive" />
          </Button>
        </div>
      </div>
    </div>
  </div>
</template>
