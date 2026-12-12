<script setup lang="ts">
import { ref } from 'vue'
import { FileType, Loader2, UploadCloud, XCircle } from '@lucide/vue'
import { toast } from 'vue-sonner'
import { Button } from '@mts241alikhlash/ui/button'
import { formatSize } from '../logic/formatSize'
import { isValidExcelFile } from '../logic/isValidExcelFile'
import { isWithinUploadLimit } from '../logic/isWithinUploadLimit'

const props = defineProps<{
  file: File | null
  isProcessing: boolean
}>()

const emit = defineEmits<{
  'update:file': [file: File | null]
}>()

const isDragging = ref(false)
const fileInput = ref<HTMLInputElement | null>(null)

function onDragOver(event: DragEvent) {
  event.preventDefault()
  if (!props.isProcessing) isDragging.value = true
}

function onDragLeave(event: DragEvent) {
  event.preventDefault()
  isDragging.value = false
}

function handleFileSelect(candidate: File) {
  if (!isWithinUploadLimit(candidate)) {
    toast.error('Maaf, ukuran file melebihi batas maksimal 5 MB.')
    return
  }
  if (!isValidExcelFile(candidate)) {
    toast.error(
      'Maaf, format file tidak didukung. Harap unggah file dalam format Excel (.xlsx).',
    )
    return
  }
  emit('update:file', candidate)
}

function onDrop(event: DragEvent) {
  event.preventDefault()
  isDragging.value = false
  if (props.isProcessing) return
  const candidate = event.dataTransfer?.files?.item(0)
  if (candidate) handleFileSelect(candidate)
}

function onFileChange(event: Event) {
  const target = event.target as HTMLInputElement
  const candidate = target.files?.item(0)
  if (candidate) handleFileSelect(candidate)
}

function clearFile() {
  if (props.isProcessing) return
  emit('update:file', null)
  if (fileInput.value) fileInput.value.value = ''
}
</script>

<template>
  <div
    v-if="!isProcessing && !file"
    class="flex cursor-pointer flex-col items-center justify-center gap-3 rounded-xl border-2 border-dashed p-8 text-center transition-colors hover:bg-muted/50"
    :class="
      isDragging ? 'border-primary bg-primary/5' : 'border-muted-foreground/25'
    "
    @dragover="onDragOver"
    @dragleave="onDragLeave"
    @drop="onDrop"
    @click="!isProcessing && fileInput?.click()"
  >
    <div
      class="rounded-full bg-primary/10 p-3 text-primary ring-4 ring-primary/5"
    >
      <UploadCloud class="size-6" />
    </div>
    <div>
      <p class="text-sm font-medium text-foreground">
        Klik atau tarik file ke sini
      </p>
      <p class="mt-1 text-xs text-muted-foreground">
        Hanya mendukung format .xlsx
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
    v-else-if="!isProcessing && file"
    class="flex items-center justify-between rounded-xl border bg-muted/30 p-4"
  >
    <div class="flex items-center gap-3 overflow-hidden">
      <div class="shrink-0 rounded-lg bg-success/10 p-2 text-success">
        <FileType class="size-5" />
      </div>
      <div class="min-w-0 pr-4">
        <p class="truncate text-sm font-medium text-foreground">
          {{ file.name }}
        </p>
        <p class="text-xs text-muted-foreground">
          {{ formatSize(file.size) }}
        </p>
      </div>
    </div>
    <Button
      type="button"
      variant="ghost"
      size="icon"
      class="shrink-0 text-muted-foreground hover:text-destructive"
      aria-label="Hapus berkas"
      @click="clearFile"
    >
      <XCircle class="size-4" />
    </Button>
  </div>

  <div
    v-else
    class="space-y-4 rounded-xl border bg-muted/10 p-4"
  >
    <div class="flex flex-col items-center gap-3 py-2">
      <Loader2 class="size-8 animate-spin text-primary" />
      <div class="text-center">
        <p class="text-sm font-medium">Memproses Data</p>
        <p class="mt-1 text-xs text-muted-foreground">
          Mohon tunggu sementara data sedang diproses di server...
        </p>
      </div>
    </div>
  </div>
</template>
