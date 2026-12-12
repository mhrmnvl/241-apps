<script setup lang="ts">
import { ImagePlus } from '@lucide/vue'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import type { MediaLibraryItem } from '../types'

defineProps<{
  items: MediaLibraryItem[]
  selectedId: string | null
  hasSelected: boolean
  loading: boolean
  canReadLibrary: boolean
  canUpload: boolean
  withCaption: boolean
  requireAltText: boolean
}>()

const altText = defineModel<string>('altText', { required: true })
const caption = defineModel<string>('caption', { required: true })
const emit = defineEmits<{ select: [id: string] }>()
</script>

<template>
  <p
    v-if="!canReadLibrary && !canUpload"
    class="py-8 text-center text-sm text-muted-foreground"
  >
    Anda tidak memiliki izin untuk mengakses pustaka media atau mengunggah
    berkas.
  </p>

  <p
    v-else-if="canReadLibrary && loading && items.length === 0"
    class="py-8 text-center text-sm text-muted-foreground"
  >
    Memuat galeri…
  </p>

  <div
    v-else-if="items.length === 0"
    class="rounded-md border border-dashed p-6 text-center"
  >
    <ImagePlus class="mx-auto size-8 text-muted-foreground" />
    <p class="mt-2 text-sm text-muted-foreground">
      {{
        canReadLibrary
          ? 'Belum ada gambar. Unggah yang pertama.'
          : 'Unggah gambar baru untuk langsung dipakai.'
      }}
    </p>
  </div>

  <div
    v-else
    class="grid max-h-72 grid-cols-3 gap-3 overflow-y-auto sm:grid-cols-4"
  >
    <button
      v-for="item in items"
      :key="item.id"
      type="button"
      class="overflow-hidden rounded-md border-2 transition-colors"
      :class="selectedId === item.id ? 'border-primary' : 'border-transparent'"
      :aria-pressed="selectedId === item.id"
      @click="emit('select', item.id)"
    >
      <img
        :src="item.previewUrl"
        :alt="item.originalName"
        loading="lazy"
        class="aspect-square w-full object-cover"
      />
    </button>
  </div>

  <div
    v-if="hasSelected"
    class="space-y-3"
  >
    <div class="space-y-1.5">
      <Label for="media-alt">
        Teks alternatif
        <span
          v-if="requireAltText"
          class="text-destructive"
        >
          *
        </span>
      </Label>
      <Input
        id="media-alt"
        v-model="altText"
        placeholder="Jelaskan isi gambar, mis. Penyerahan piala di aula madrasah"
      />
    </div>
    <div
      v-if="withCaption"
      class="space-y-1.5"
    >
      <Label for="media-caption">Keterangan (opsional)</Label>
      <Input
        id="media-caption"
        v-model="caption"
        placeholder="Keterangan singkat foto"
      />
    </div>
  </div>
</template>
