<script setup lang="ts">
import { ImageOff } from '@lucide/vue'
import { FileDropzone } from '@mts241alikhlash/ui'
import { Label } from '@mts241alikhlash/ui/label'
import { toast } from 'vue-sonner'
import { extractFirstFile, validateImageUpload } from '@/shared/api/imageUpload'

defineProps<{
  previewUrl: string | null
  fileName: string | null
  disabled?: boolean
}>()

const emit = defineEmits<{
  select: [file: File]
  clear: []
}>()

function handleSignatureSelect(event: Event): void {
  const file = extractFirstFile(event)
  if (!file) return
  const validationError = validateImageUpload(file)
  if (validationError) {
    toast.error(validationError)
    return
  }
  emit('select', file)
}
</script>

<template>
  <div class="space-y-2">
    <Label>Gambar Tanda Tangan (Opsional)</Label>
    <div
      class="flex h-24 items-center justify-center rounded-md border bg-muted/30 p-2"
    >
      <img
        v-if="previewUrl"
        :src="previewUrl"
        alt="Pratinjau tanda tangan"
        class="max-h-full max-w-full object-contain"
      />
      <div
        v-else
        class="flex flex-col items-center gap-1 text-muted-foreground"
      >
        <ImageOff
          class="size-4"
          aria-hidden="true"
        />
        <span class="text-control">Belum ada tanda tangan</span>
      </div>
    </div>
    <FileDropzone
      accept=".png,.jpg,.jpeg,.webp"
      aria-label="Unggah tanda tangan penandatangan"
      placeholder="Klik atau tarik gambar tanda tangan ke sini"
      hint="PNG transparan disarankan (maks 5 MB)"
      :file-name="fileName"
      clearable
      :disabled="disabled"
      @change="handleSignatureSelect"
      @clear="emit('clear')"
    />
  </div>
</template>
