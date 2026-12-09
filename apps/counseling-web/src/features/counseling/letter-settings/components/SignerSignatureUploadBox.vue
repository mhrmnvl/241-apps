<script setup lang="ts">
import { ref, watch } from 'vue'
import { FileDropzone } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import AuthenticatedAssetImage from '@/shared/components/AuthenticatedAssetImage.vue'
import type { LetterSigner } from '../types'

const props = defineProps<{
  signer: LetterSigner
  uploading?: boolean
  uploadSignature: (payload: {
    id: string
    file: File
  }) => Promise<LetterSigner>
}>()

const selectedSignature = ref<File | null>(null)

watch(
  () => props.signer.id,
  () => {
    selectedSignature.value = null
  },
)

function onSignatureFileChange(event: Event) {
  const target = event.target
  if (!(target instanceof HTMLInputElement)) return
  selectedSignature.value = target.files?.[0] ?? null
}

async function handleSignatureUpload() {
  if (!selectedSignature.value || props.uploading) return
  try {
    await props.uploadSignature({
      id: props.signer.id,
      file: selectedSignature.value,
    })
    selectedSignature.value = null
  } catch {
    return
  }
}
</script>

<template>
  <div class="space-y-3 rounded-md border bg-muted/20 p-4">
    <p class="text-sm font-semibold">Gambar Tanda Tangan Digital</p>
    <div
      v-if="signer.signatureAttachmentId"
      class="flex h-20 items-center justify-center rounded-md border bg-card p-2"
    >
      <AuthenticatedAssetImage
        :attachment-id="signer.signatureAttachmentId"
        :alt="`Tanda tangan ${signer.name}`"
        img-class="max-h-16 w-auto object-contain"
        fallback-text="Pratinjau tidak tersedia"
        show-loading
      />
    </div>
    <FileDropzone
      accept=".png,.jpg,.jpeg,.webp"
      hint="PNG transparan direkomendasikan (maksimal 5 MB)"
      :file-name="selectedSignature?.name ?? null"
      clearable
      :disabled="uploading"
      aria-label="Unggah tanda tangan"
      @change="onSignatureFileChange"
      @clear="selectedSignature = null"
    />
    <div class="flex justify-end">
      <Button
        type="button"
        variant="outline"
        size="sm"
        :disabled="!selectedSignature || uploading"
        @click="() => void handleSignatureUpload()"
      >
        {{ uploading ? 'Mengunggah...' : 'Unggah Gambar Tanda Tangan' }}
      </Button>
    </div>
  </div>
</template>
