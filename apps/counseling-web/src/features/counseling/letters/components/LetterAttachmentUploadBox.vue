<script setup lang="ts">
import { ref } from 'vue'
import { FileDropzone } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import type { LetterAttachment, UploadLetterAttachmentInput } from '../types'

const props = defineProps<{
  nextSortOrder: number
  uploading?: boolean
  uploadAttachment: (
    input: UploadLetterAttachmentInput,
  ) => Promise<LetterAttachment>
}>()

const selectedFile = ref<File | null>(null)
const label = ref('')
const includeInPrint = ref(true)

function onFileChange(event: Event) {
  const target = event.target
  if (!(target instanceof HTMLInputElement)) return
  selectedFile.value = target.files?.[0] ?? null
}

async function submitUpload() {
  if (!selectedFile.value || props.uploading) return
  try {
    await props.uploadAttachment({
      file: selectedFile.value,
      label: label.value.trim() || undefined,
      includeInPrint: includeInPrint.value,
      sortOrder: props.nextSortOrder,
    })
    selectedFile.value = null
    label.value = ''
    includeInPrint.value = true
  } catch {
    return
  }
}
</script>

<template>
  <div class="space-y-3 rounded-md border bg-muted/20 p-4">
    <FileDropzone
      accept=".jpg,.jpeg,.png,.webp,.pdf"
      hint="Format JPG, PNG, WebP, atau PDF maksimal 10 MB"
      :file-name="selectedFile?.name ?? null"
      clearable
      :disabled="uploading"
      aria-label="Unggah lampiran surat"
      @change="onFileChange"
      @clear="selectedFile = null"
    />

    <div class="flex flex-col gap-3 sm:flex-row sm:items-end">
      <div class="flex-1">
        <FloatingField
          name="letterAttachmentLabel"
          label="Keterangan Lampiran"
          always-float
        >
          <FormControl>
            <Input
              name="letterAttachmentLabel"
              :model-value="label"
              maxlength="200"
              placeholder="Contoh: Surat keterangan dokter"
              :disabled="uploading"
              @update:model-value="label = String($event)"
            />
          </FormControl>
        </FloatingField>
      </div>

      <Label
        class="flex cursor-pointer items-center gap-2 text-xs font-normal sm:pb-2"
      >
        <Checkbox
          :model-value="includeInPrint"
          :disabled="uploading"
          @update:model-value="includeInPrint = Boolean($event)"
        />
        <span>Ikut cetak PDF</span>
      </Label>

      <Button
        type="button"
        :disabled="!selectedFile || uploading"
        @click="() => void submitUpload()"
      >
        {{ uploading ? 'Mengunggah...' : 'Unggah Lampiran' }}
      </Button>
    </div>
  </div>
</template>
