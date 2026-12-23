<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref, watch } from 'vue'
import { FileDropzone } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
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
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>
          {{
            replacing
              ? 'Ganti Scan Surat Bertanda Tangan'
              : 'Unggah Scan Surat Bertanda Tangan'
          }}
        </DialogTitle>
        <DialogDescription>
          Unggah pindaian surat fisik yang sudah ditandatangani dan distempel
          sebagai arsip digital resmi.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <Alert
          v-if="errorMessage"
          variant="destructive"
          role="alert"
        >
          <AlertDescription>{{ errorMessage }}</AlertDescription>
        </Alert>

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
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="uploading"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="!selectedFile || uploading"
          @click="() => void submitUpload()"
        >
          {{ uploading ? 'Mengunggah...' : 'Simpan Arsip Scan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
