<script setup lang="ts">
import { computed, onBeforeUnmount, watch } from 'vue'
import { ChevronLeft, ChevronRight, X } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import type { PublicGalleryPhoto } from '../types'

const props = defineProps<{
  photos: PublicGalleryPhoto[]
  activeIndex: number | null
}>()

const emit = defineEmits<{
  'update:activeIndex': [index: number | null]
}>()

const activePhoto = computed(() =>
  props.activeIndex === null ? null : (props.photos[props.activeIndex] ?? null),
)

function close() {
  emit('update:activeIndex', null)
}

function step(delta: number) {
  if (props.activeIndex === null) return
  const next = props.activeIndex + delta
  if (next < 0 || next >= props.photos.length) return
  emit('update:activeIndex', next)
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape') close()
  if (event.key === 'ArrowRight') step(1)
  if (event.key === 'ArrowLeft') step(-1)
}

watch(
  () => props.activeIndex !== null,
  (isOpen) => {
    if (isOpen) window.addEventListener('keydown', onKeydown)
    else window.removeEventListener('keydown', onKeydown)
  },
  { immediate: true },
)

onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown))
</script>

<template>
  <div
    v-if="activePhoto"
    class="fixed inset-0 z-50 flex flex-col items-center justify-center bg-black/90 p-4"
    role="dialog"
    aria-modal="true"
    @click.self="close"
  >
    <img
      :src="activePhoto.imageUrl"
      :alt="activePhoto.altText"
      class="max-h-[80vh] max-w-full object-contain"
    />

    <p
      v-if="activePhoto.caption"
      class="mt-4 max-w-2xl text-center text-sm text-white/80"
    >
      {{ activePhoto.caption }}
    </p>

    <div class="mt-4 flex items-center gap-4">
      <Button
        variant="secondary"
        size="icon"
        aria-label="Foto sebelumnya"
        :disabled="activeIndex === 0"
        @click="step(-1)"
      >
        <ChevronLeft class="size-4" />
      </Button>
      <span class="text-sm text-white/70">
        {{ (activeIndex ?? 0) + 1 }} / {{ photos.length }}
      </span>
      <Button
        variant="secondary"
        size="icon"
        aria-label="Foto berikutnya"
        :disabled="(activeIndex ?? 0) >= photos.length - 1"
        @click="step(1)"
      >
        <ChevronRight class="size-4" />
      </Button>
    </div>

    <Button
      variant="secondary"
      size="icon"
      class="absolute right-4 top-4"
      aria-label="Tutup"
      @click="close"
    >
      <X class="size-4" />
    </Button>
  </div>
</template>
