<script setup lang="ts">
import { compressImage } from '@mts241alikhlash/web-shared/utils/compress-image'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { RotateCcw, Trash2, Upload } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { imageFileError } from '@/shared/format'
import { imageUrl } from '../../landing/composables/useLandingContent'
import type { LandingImageRef } from '../../landing/types'
import type { LandingImagePurpose } from '../../shared/types'
import { uploadLandingImage } from '../api/landingAdminApi'

const props = defineProps<{
  modelValue: LandingImageRef | null
  label: string
  purpose: LandingImagePurpose
  optional?: boolean
  builtIn?: string
  disabled?: boolean
  error?: string
}>()

const emit = defineEmits<{
  'update:modelValue': [value: LandingImageRef | null]
}>()

const uploading = ref(false)
const fileInput = ref<HTMLInputElement | null>(null)
const previewSrc = computed(() =>
  props.modelValue ? imageUrl(props.modelValue) : null,
)

async function onFileSelected(event: Event): Promise<void> {
  const input = event.target as HTMLInputElement
  const picked = input.files?.[0]
  input.value = ''
  const file = picked && (await compressImage(picked))
  if (!file) return

  const validationError = imageFileError(file)
  if (validationError) {
    toast.error(validationError)
    return
  }

  uploading.value = true
  try {
    const uploaded = await uploadLandingImage(file, props.purpose)
    emit('update:modelValue', { imageId: uploaded.id })
    toast.success('Gambar berhasil diunggah.')
  } catch (err: unknown) {
    toast.error(readServiceError(err, 'Gagal mengunggah gambar.'))
  } finally {
    uploading.value = false
  }
}
</script>

<template>
  <div class="space-y-2">
    <p class="text-sm font-medium">{{ label }}</p>

    <div class="flex flex-wrap items-center gap-4">
      <div
        class="flex size-24 items-center justify-center overflow-hidden rounded-md border bg-muted/30"
      >
        <img
          v-if="previewSrc"
          :src="previewSrc"
          :alt="label"
          class="size-full object-cover"
        />
        <span
          v-else
          class="px-2 text-center text-xs text-muted-foreground"
        >
          Belum ada gambar
        </span>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <input
          ref="fileInput"
          type="file"
          accept="image/jpeg,image/png,image/webp"
          class="hidden"
          :disabled="disabled || uploading"
          @change="onFileSelected"
        />
        <Button
          type="button"
          variant="outline"
          size="sm"
          :disabled="disabled || uploading"
          @click="fileInput?.click()"
        >
          <Upload class="size-3.5" />
          {{ uploading ? 'Mengunggah...' : 'Unggah gambar' }}
        </Button>

        <Button
          v-if="builtIn"
          type="button"
          variant="ghost"
          size="sm"
          :disabled="disabled || uploading"
          @click="emit('update:modelValue', { src: builtIn })"
        >
          <RotateCcw class="size-3.5" />
          Gambar bawaan
        </Button>

        <Button
          v-if="optional && modelValue"
          type="button"
          variant="ghost"
          size="sm"
          :disabled="disabled || uploading"
          @click="emit('update:modelValue', null)"
        >
          <Trash2 class="size-3.5" />
          Hapus
        </Button>
      </div>
    </div>

    <p
      v-if="error"
      class="text-xs text-destructive"
    >
      {{ error }}
    </p>
  </div>
</template>
