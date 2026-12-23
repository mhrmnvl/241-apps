<script setup lang="ts">
import { ref } from 'vue'
import { Upload } from '@lucide/vue'
import { toast } from 'vue-sonner'
import { compressImage } from '@mts241alikhlash/web-shared/utils/compress-image'
import { Button } from '@mts241alikhlash/ui/button'
import { Card, CardContent } from '@mts241alikhlash/ui/card'

const MAX_FILE_BYTES = 5 * 1024 * 1024

defineProps<{
  isUploading: boolean
}>()

const emit = defineEmits<{
  upload: [file: File]
}>()

const fileInput = ref<HTMLInputElement | null>(null)
const isDragging = ref(false)

function openPicker() {
  fileInput.value?.click()
}

async function submitFile(picked: File | undefined) {
  const file = picked && (await compressImage(picked))
  if (!file) return
  if (file.size > MAX_FILE_BYTES) {
    toast.error('Ukuran berkas melebihi batas maksimal 5 MB.')
    return
  }
  emit('upload', file)
}

function handleFileChange(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  void submitFile(file)
}

function handleDragOver(event: DragEvent) {
  event.preventDefault()
  isDragging.value = true
}

function handleDragLeave() {
  isDragging.value = false
}

function handleDrop(event: DragEvent) {
  event.preventDefault()
  isDragging.value = false
  void submitFile(event.dataTransfer?.files?.[0])
}
</script>

<template>
  <Card
    data-testid="file-upload-dropzone"
    class="border-2 border-dashed bg-muted/20 transition-colors hover:bg-muted/30"
    :class="isDragging ? 'border-primary bg-primary/5' : ''"
    @dragover="handleDragOver"
    @dragleave="handleDragLeave"
    @drop="handleDrop"
    @click="openPicker"
  >
    <CardContent variant="standard">
      <div
        class="flex cursor-pointer flex-col items-center justify-center py-6 text-center"
      >
        <div class="mb-4 rounded-full bg-primary/10 p-4 text-primary">
          <Upload class="size-8" />
        </div>
        <h3 class="mb-1 text-base font-semibold">Unggah Berkas Baru</h3>
        <p class="mx-auto mb-4 max-w-[220px] text-xs text-muted-foreground">
          Tarik &amp; lepas berkas Anda di sini, atau klik untuk memilih berkas
          dari komputer Anda.
        </p>
        <input
          ref="fileInput"
          type="file"
          class="hidden"
          @change="handleFileChange"
        />
        <Button
          type="button"
          size="sm"
          :disabled="isUploading"
          @click.stop="openPicker"
        >
          {{ isUploading ? 'Mengunggah...' : 'Pilih Berkas' }}
        </Button>
      </div>
    </CardContent>
  </Card>
</template>
