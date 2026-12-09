<script setup lang="ts">
import { ref, watch } from 'vue'
import { toast } from 'vue-sonner'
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
import { extractFirstFile } from '@/shared/api/imageUpload'
import { validateArchiveUpload } from '../schemas/outgoingSchemas'
import type { OutgoingLetter } from '../types'

const props = defineProps<{
  open: boolean
  letter: OutgoingLetter | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { id: string; file: File }]
}>()

const selectedFile = ref<File | null>(null)

watch(
  () => [props.open, props.letter] as const,
  ([isOpen]) => {
    if (!isOpen) return
    selectedFile.value = null
  },
  { immediate: true },
)

function handleFileSelect(event: Event): void {
  const file = extractFirstFile(event)
  if (!file) return
  const validationError = validateArchiveUpload(file)
  if (validationError) {
    toast.error(validationError)
    return
  }
  selectedFile.value = file
}

function submitFile(): void {
  if (!props.letter || !selectedFile.value) return
  emit('submit', { id: props.letter.id, file: selectedFile.value })
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="md"
      data-testid="upload-scan-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>Unggah Berkas Scan Arsip</DialogTitle>
        <DialogDescription>
          Unggah salinan PDF atau gambar surat bertanda tangan dan berstempel
          sebagai arsip permanen.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-3">
        <Alert
          v-if="errorMessage"
          variant="destructive"
          role="alert"
        >
          <AlertDescription>{{ errorMessage }}</AlertDescription>
        </Alert>

        <dl
          v-if="letter"
          class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
        >
          <div class="flex flex-col gap-0.5">
            <dt class="text-control text-muted-foreground">Nomor Surat</dt>
            <dd class="text-control font-medium text-foreground tabular-nums">
              {{ letter.letterNumber || 'Belum Terbit' }}
            </dd>
          </div>
          <div class="flex flex-col gap-0.5">
            <dt class="text-control text-muted-foreground">Perihal</dt>
            <dd class="text-control font-medium text-foreground">
              {{ letter.subject || '-' }}
            </dd>
          </div>
        </dl>

        <p
          v-if="letter?.archiveFileOriginalName"
          class="text-control text-muted-foreground"
        >
          Berkas saat ini:
          <span class="font-medium text-foreground">{{
            letter.archiveFileOriginalName
          }}</span>
        </p>

        <FileDropzone
          accept=".pdf,.png,.jpg,.jpeg,.webp"
          aria-label="Unggah berkas scan surat"
          placeholder="Klik atau tarik PDF/gambar scan ke sini"
          hint="PDF, PNG, JPG, atau WebP (maks 5 MB)"
          :file-name="selectedFile?.name ?? null"
          clearable
          :disabled="submitting"
          @change="handleFileSelect"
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
          :disabled="submitting"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="submitting || !selectedFile"
          @click="submitFile"
        >
          {{ submitting ? 'Mengunggah...' : 'Unggah Berkas' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
