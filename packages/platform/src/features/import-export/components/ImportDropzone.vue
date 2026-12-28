<script setup lang="ts">
import { ref } from 'vue'
import { FileType, Loader2, UploadCloud, XCircle } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { toast } from 'vue-sonner'
import { formatBytes } from '@mts241alikhlash/web-shared/utils/format'
import { isValidExcelFile } from '../logic/isValidExcelFile'
import { isWithinUploadLimit } from '../logic/isWithinUploadLimit'

const props = defineProps<{
  selectedFile: File | null
  isProcessing: boolean
}>()

const emit = defineEmits<{ 'update:selectedFile': [file: File | null] }>()

const isDragging = ref(false)
const fileInput = ref<HTMLInputElement | null>(null)

function selectFile(file: File) {
  if (!isWithinUploadLimit(file)) {
    toast.error('Maaf, ukuran file melebihi batas maksimal 5 MB.')
    return
  }
  if (!isValidExcelFile(file)) {
    toast.error('Format file tidak didukung. Harap unggah file Excel (.xlsx).')
    return
  }
  emit('update:selectedFile', file)
}

function onDrop(e: DragEvent) {
  e.preventDefault()
  isDragging.value = false
  if (props.isProcessing) return
  const file = e.dataTransfer?.files.item(0)
  if (file) selectFile(file)
}

function onFileChange(e: Event) {
  const target = e.target
  if (!(target instanceof HTMLInputElement)) return
  const file = target.files?.item(0)
  if (file) selectFile(file)
}

function clearFile() {
  if (props.isProcessing) return
  emit('update:selectedFile', null)
  if (fileInput.value) fileInput.value.value = ''
}
</script>

<template>
  <div
    v-if="!isProcessing && !selectedFile"
    class="flex cursor-pointer flex-col items-center justify-center gap-3 rounded-xl border-2 border-dashed p-6 text-center transition-colors"
    :class="
      isDragging
        ? 'border-primary bg-primary/5'
        : 'border-muted-foreground/25 hover:border-primary/50'
    "
    @dragover.prevent="!isProcessing && (isDragging = true)"
    @dragleave.prevent="isDragging = false"
    @drop="onDrop"
    @click="!isProcessing && fileInput?.click()"
  >
    <div class="rounded-full bg-primary/10 p-3 text-primary">
      <UploadCloud class="size-6" />
    </div>
    <div>
      <p class="text-sm font-medium">Klik atau tarik file ke sini</p>
      <p class="mt-1 text-xs text-muted-foreground">
        Hanya mendukung format .xlsx (maks. 5 MB)
      </p>
    </div>
    <input
      ref="fileInput"
      type="file"
      accept=".xlsx"
      class="hidden"
      aria-label="Pilih file spreadsheet Excel"
      @change="onFileChange"
    />
  </div>

  <div
    v-else-if="!isProcessing && selectedFile"
    class="flex items-center justify-between rounded-xl border bg-muted/30 p-4"
  >
    <div class="flex items-center gap-3 overflow-hidden">
      <div class="shrink-0 rounded-lg bg-success-soft p-2 text-success">
        <FileType class="size-5" />
      </div>
      <div class="min-w-0 pr-4">
        <p class="truncate text-sm font-medium">{{ selectedFile.name }}</p>
        <p class="text-xs text-muted-foreground">
          {{ formatBytes(selectedFile.size) }}
        </p>
      </div>
    </div>
    <Button
      variant="ghost"
      size="icon"
      aria-label="Hapus berkas"
      class="shrink-0 text-muted-foreground hover:text-destructive"
      @click="clearFile"
    >
      <XCircle class="size-4" />
    </Button>
  </div>

  <div
    v-else
    class="flex flex-col items-center gap-3 rounded-xl border bg-muted/10 p-5 text-center"
  >
    <Loader2 class="size-8 animate-spin text-primary" />
    <div>
      <p class="text-sm font-medium">Memproses Data</p>
      <p class="mt-1 text-xs text-muted-foreground">
        Mohon tunggu sementara data sedang diproses di server...
      </p>
    </div>
  </div>
</template>
