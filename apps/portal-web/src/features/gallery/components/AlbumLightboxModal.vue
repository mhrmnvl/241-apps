<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { ChevronLeft, ChevronRight, Pause, Play } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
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

const SLIDE_MS = 4000
const isPlaying = ref(false)
let timer: number | undefined

const isLast = computed(
  () => (props.activeIndex ?? 0) >= props.photos.length - 1,
)

function pause() {
  isPlaying.value = false
}

function play() {
  if (isLast.value) emit('update:activeIndex', 0)
  isPlaying.value = true
}

watch([isPlaying, () => props.activeIndex], ([playing, index]) => {
  window.clearTimeout(timer)
  if (!playing) return
  if (index === null || isLast.value) return pause()
  timer = window.setTimeout(
    () => emit('update:activeIndex', index + 1),
    SLIDE_MS,
  )
})

function close() {
  emit('update:activeIndex', null)
}

function step(delta: number) {
  if (props.activeIndex === null) return
  pause()
  const next = props.activeIndex + delta
  if (next < 0 || next >= props.photos.length) return
  emit('update:activeIndex', next)
}

onBeforeUnmount(() => window.clearTimeout(timer))
</script>

<template>
  <Dialog
    :open="activePhoto !== null"
    @update:open="close"
  >
    <DialogContent
      size="xl"
      class="sm:max-w-5xl"
      :aria-describedby="undefined"
      @keydown.left="step(-1)"
      @keydown.right="step(1)"
    >
      <DialogHeader standard>
        <DialogTitle>
          Foto {{ (activeIndex ?? 0) + 1 }} dari {{ photos.length }}
        </DialogTitle>
      </DialogHeader>
      <div
        v-if="activePhoto"
        class="flex min-h-0 flex-col items-center gap-4 p-4"
      >
        <img
          :src="activePhoto.imageUrl"
          :alt="activePhoto.altText"
          class="min-h-0 max-h-[75dvh] max-w-full object-contain"
        />
        <p
          v-if="activePhoto.caption"
          class="text-center"
        >
          {{ activePhoto.caption }}
        </p>
        <div class="flex shrink-0 items-center gap-2">
          <Button
            variant="outline"
            size="icon"
            aria-label="Foto sebelumnya"
            :disabled="activeIndex === 0"
            @click="step(-1)"
          >
            <ChevronLeft />
          </Button>
          <Button
            v-if="photos.length > 1"
            variant="outline"
            @click="isPlaying ? pause() : play()"
          >
            <component :is="isPlaying ? Pause : Play" />
            {{ isPlaying ? 'Jeda' : 'Putar otomatis' }}
          </Button>
          <Button
            variant="outline"
            size="icon"
            aria-label="Foto berikutnya"
            :disabled="isLast"
            @click="step(1)"
          >
            <ChevronRight />
          </Button>
        </div>
      </div>
    </DialogContent>
  </Dialog>
</template>
