<script setup lang="ts">
import { ref } from 'vue'
import { FileDropzone } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import AuthenticatedAssetImage from '@/shared/components/AuthenticatedAssetImage.vue'
import type { LetterAssetKind, LetterSettings } from '../types'

const props = defineProps<{
  kind: LetterAssetKind
  title: string
  hint: string
  attachmentId: string | null | undefined
  uploading?: boolean
  uploadAsset: (payload: {
    kind: LetterAssetKind
    file: File
  }) => Promise<LetterSettings>
}>()

const selectedFile = ref<File | null>(null)

function onFileChange(event: Event) {
  const target = event.target
  if (!(target instanceof HTMLInputElement)) return
  selectedFile.value = target.files?.[0] ?? null
}

function clearFile() {
  selectedFile.value = null
}

async function submitUpload() {
  if (!selectedFile.value || props.uploading) return
  try {
    await props.uploadAsset({ kind: props.kind, file: selectedFile.value })
    selectedFile.value = null
  } catch {
    return
  }
}
</script>

<template>
  <div class="space-y-3 rounded-md border bg-muted/20 p-4">
    <div class="flex items-center justify-between gap-2">
      <p class="text-sm font-semibold">{{ title }}</p>
      <span
        v-if="!attachmentId"
        class="text-xs text-muted-foreground"
      >
        Belum ada berkas
      </span>
    </div>

    <div
      v-if="attachmentId"
      class="flex h-24 items-center justify-center rounded-md border bg-card p-2"
    >
      <AuthenticatedAssetImage
        :attachment-id="attachmentId"
        :alt="title"
        img-class="max-h-20 w-auto object-contain"
        fallback-text="Pratinjau tidak tersedia"
        show-loading
      />
    </div>

    <FileDropzone
      accept=".png,.jpg,.jpeg,.webp"
      :hint="hint"
      :file-name="selectedFile?.name ?? null"
      clearable
      :disabled="uploading"
      :aria-label="`Unggah ${title}`"
      @change="onFileChange"
      @clear="clearFile"
    />

    <div class="flex justify-end">
      <Button
        type="button"
        variant="outline"
        size="sm"
        :disabled="!selectedFile || uploading"
        @click="() => void submitUpload()"
      >
        {{ uploading ? 'Mengunggah...' : `Unggah ${title}` }}
      </Button>
    </div>
  </div>
</template>
