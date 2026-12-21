<script setup lang="ts">
import { ref, watch } from 'vue'
import { ImagePlus, Trash2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { processQuestionImage } from '@/shared/storage/image-processor'

const props = defineProps<{
  modelValue?: string
  resetKey: number
}>()

const emit = defineEmits<{
  'update:modelValue': [value: string | undefined]
  'update:processing': [value: boolean]
  error: [message: string | null]
}>()

const processing = ref(false)
let requestSeq = 0

watch(
  () => props.resetKey,
  () => {
    requestSeq += 1
    processing.value = false
    emit('update:processing', false)
  },
)

async function onImageSelected(event: Event): Promise<void> {
  const input = event.target as HTMLInputElement | null
  const file = input?.files?.[0]
  if (!file) return
  requestSeq += 1
  const currentSeq = requestSeq
  processing.value = true
  emit('update:processing', true)
  emit('error', null)
  try {
    const result = await processQuestionImage(file)
    if (currentSeq !== requestSeq) return
    if (!result.ok) {
      emit('error', result.error)
      return
    }
    emit('update:modelValue', result.dataUrl)
  } finally {
    if (currentSeq === requestSeq) {
      processing.value = false
      emit('update:processing', false)
    }
    if (input) input.value = ''
  }
}
</script>

<template>
  <div class="space-y-2">
    <span class="block text-sm font-medium">Gambar Soal (opsional)</span>
    <div class="flex items-center gap-2">
      <label
        for="q-image"
        class="inline-flex cursor-pointer items-center gap-2 rounded-md border border-input bg-background px-3 py-2 text-sm hover:bg-muted"
      >
        <ImagePlus class="size-4" />
        {{ processing ? 'Memproses...' : 'Pilih Gambar' }}
      </label>
      <input
        id="q-image"
        type="file"
        accept="image/png,image/jpeg,image/webp"
        class="sr-only"
        @change="onImageSelected"
      />
      <Button
        v-if="modelValue"
        type="button"
        size="sm"
        variant="ghost"
        @click="emit('update:modelValue', undefined)"
      >
        <Trash2 class="size-4" />
        Hapus
      </Button>
    </div>

    <img
      v-if="modelValue"
      :src="modelValue"
      alt="Pratinjau gambar soal"
      class="max-h-40 rounded-md border border-border object-contain"
    />
  </div>
</template>
