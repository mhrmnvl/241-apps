<script setup lang="ts">
import { ref } from 'vue'
import { ImagePlus } from '@lucide/vue'
import { FileDropzone } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import type { IncidentEvidence, UploadEvidenceInput } from '../types'
import IncidentEvidenceCard from './IncidentEvidenceCard.vue'

const props = defineProps<{
  evidences: readonly IncidentEvidence[]
  canUpload: boolean
  canDelete: boolean
  uploading?: boolean
  deleting?: boolean
  uploadEvidence: (input: UploadEvidenceInput) => Promise<IncidentEvidence>
}>()

const emit = defineEmits<{
  delete: [evidenceId: string]
}>()

const selectedFile = ref<File | null>(null)
const caption = ref('')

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
    await props.uploadEvidence({
      file: selectedFile.value,
      caption: caption.value.trim() || undefined,
      sortOrder: props.evidences.length + 1,
    })
    selectedFile.value = null
    caption.value = ''
  } catch {
    return
  }
}
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <CardTitle size="md">
        Bukti &amp; Dokumentasi ({{ evidences.length }})
      </CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <div
        v-if="canUpload"
        class="space-y-3 rounded-md border bg-muted/20 p-4"
      >
        <FileDropzone
          accept=".jpg,.jpeg,.png,.webp,.pdf"
          hint="Format JPG, PNG, WebP, atau PDF maksimal 10 MB"
          :file-name="selectedFile?.name ?? null"
          clearable
          :disabled="uploading"
          aria-label="Unggah bukti insiden"
          @change="onFileChange"
          @clear="clearFile"
        />

        <div class="flex flex-col gap-3 sm:flex-row sm:items-end">
          <div class="flex-1">
            <FloatingField
              name="evidenceCaption"
              label="Keterangan Bukti"
              always-float
            >
              <FormControl>
                <Input
                  name="evidenceCaption"
                  :model-value="caption"
                  maxlength="255"
                  placeholder="Contoh: Foto gerbang saat kejadian"
                  :disabled="uploading"
                  @update:model-value="caption = String($event)"
                />
              </FormControl>
            </FloatingField>
          </div>
          <Button
            type="button"
            :disabled="!selectedFile || uploading"
            @click="() => void submitUpload()"
          >
            {{ uploading ? 'Mengunggah...' : 'Unggah Bukti' }}
          </Button>
        </div>
      </div>

      <Empty v-if="evidences.length === 0">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <ImagePlus aria-hidden="true" />
          </EmptyMedia>
          <EmptyTitle>Belum ada bukti terlampir</EmptyTitle>
          <EmptyDescription>
            Unggahan foto atau dokumen pendukung akan ditampilkan di sini.
          </EmptyDescription>
        </EmptyHeader>
      </Empty>

      <div
        v-else
        class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3"
      >
        <IncidentEvidenceCard
          v-for="item in evidences"
          :key="item.id"
          :evidence="item"
          :can-delete="canDelete"
          :deleting="deleting"
          @delete="emit('delete', $event)"
        />
      </div>
    </CardContent>
  </Card>
</template>
