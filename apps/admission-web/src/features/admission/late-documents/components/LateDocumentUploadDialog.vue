<script setup lang="ts">
import { FileDropzone } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { ref, watch } from 'vue'
import type { LateDocumentRowDto } from '../types'

const props = defineProps<{
  row: LateDocumentRowDto | null
  saving: boolean
}>()

const emit = defineEmits<{
  close: []
  upload: [file: File]
}>()

const file = ref<File | null>(null)

watch(
  () => props.row,
  () => {
    file.value = null
  },
)

function handlePick(event: Event): void {
  const input = event.target
  if (input instanceof HTMLInputElement) {
    file.value = input.files?.[0] ?? null
  }
}

function submit(): void {
  if (!file.value) return
  emit('upload', file.value)
}
</script>

<template>
  <Dialog
    :open="Boolean(row)"
    @update:open="(open) => !open && emit('close')"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Unggah {{ row?.documentTypeName }}</DialogTitle>
        <DialogDescription>
          {{ row?.applicantName }} · {{ row?.registrationNumber }}
        </DialogDescription>
      </DialogHeader>
      <form
        data-test="upload-form"
        class="flex flex-1 flex-col justify-between"
        @submit.prevent="submit"
      >
        <div class="dialog-body min-h-0 flex-1 space-y-2 overflow-y-auto">
          <FileDropzone
            :file-name="file?.name"
            clearable
            :disabled="saving"
            accept=".jpg,.jpeg,.png,.webp,.pdf"
            aria-label="Pilih berkas susulan"
            hint="JPG, PNG, WebP, atau PDF, maks. 5 MB"
            @change="handlePick"
            @clear="file = null"
          />
        </div>
        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="saving"
            @click="emit('close')"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="saving || !file"
          >
            {{ saving ? 'Mengunggah…' : 'Unggah' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
