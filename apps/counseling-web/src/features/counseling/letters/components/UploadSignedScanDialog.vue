<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref, watch } from 'vue'
import { FileDropzone, FormDialog } from '@mts241alikhlash/ui'
import type { LetterDetail } from '../types'

const props = defineProps<{
  open: boolean
  replacing?: boolean
  uploading?: boolean
  uploadSignedArchive: (file: File) => Promise<LetterDetail>
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
}>()

const selectedFile = ref<File | null>(null)
const errorMessage = ref<string | null>(null)

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) errorMessage.value = null
  },
)

function onFileChange(event: Event) {
  const target = event.target
  if (!(target instanceof HTMLInputElement)) return
  selectedFile.value = target.files?.[0] ?? null
}

async function submitUpload() {
  if (!selectedFile.value || props.uploading) return
  errorMessage.value = null
  try {
    await props.uploadSignedArchive(selectedFile.value)
    selectedFile.value = null
    emit('update:open', false)
  } catch (err: unknown) {
    errorMessage.value = readServiceError(
      err,
      'Gagal mengunggah scan surat bertanda tangan.',
    )
  }
}
</script>

<template>
  <FormDialog
    :open="open"
    :title="
      replacing
        ? 'Ganti Scan Surat Bertanda Tangan'
        : 'Unggah Scan Surat Bertanda Tangan'
    "
    description="Unggah pindaian surat fisik yang sudah ditandatangani dan distempel sebagai arsip digital resmi."
    submit-label="Simpan Arsip Scan"
    submitting-label="Mengunggah..."
    :submitting="uploading"
    :submit-disabled="!selectedFile"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="submitUpload"
  >
    <FileDropzone
      accept=".pdf,.jpg,.jpeg,.png,.webp"
      hint="Format PDF, JPG, PNG, atau WebP maksimal 10 MB"
      :file-name="selectedFile?.name ?? null"
      clearable
      :disabled="uploading"
      aria-label="Unggah scan bertanda tangan"
      @change="onFileChange"
      @clear="selectedFile = null"
    />
  </FormDialog>
</template>
