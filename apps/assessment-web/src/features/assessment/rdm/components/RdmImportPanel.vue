<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { AlertCircle, CheckCircle2, Download, Info, Loader2 } from '@lucide/vue'
import { toast } from 'vue-sonner'
import { FileDropzone } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { DialogBody, DialogFooter } from '@mts241alikhlash/ui/dialog'
import { rdmApi } from '../api/rdmApi'
import { useRdmImport } from '../composables/useRdmImport'
import type { RdmImportResponseDto } from '../types'
import RdmImportPreviewTable from './RdmImportPreviewTable.vue'

const props = defineProps<{
  open: boolean
  teachingAssignmentId: string
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  'import-success': [result: RdmImportResponseDto]
}>()

const importer = useRdmImport(() => props.teachingAssignmentId)
const downloading = ref(false)

async function downloadTemplate() {
  if (downloading.value) return
  downloading.value = true
  try {
    await rdmApi.downloadWorkbook(props.teachingAssignmentId, 'sumatif')
  } finally {
    downloading.value = false
  }
}

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) importer.reset()
  },
  { immediate: true },
)

const canConfirm = computed(
  () =>
    Boolean(importer.selectedFile.value) &&
    Boolean(importer.preview.value) &&
    (importer.preview.value?.sheets.length ?? 0) > 0 &&
    !importer.isPreviewing.value &&
    !importer.isImporting.value,
)

function handleFileChange(event: Event) {
  const input = event.target instanceof HTMLInputElement ? event.target : null
  void importer.setFile(input?.files?.[0] ?? null)
}

async function handleConfirm() {
  const result = await importer.confirm()
  if (!result) return
  toast.success(
    `Impor selesai: ${result.itemsCreated} penilaian dibuat, ${result.itemsUpdated} diperbarui, ${result.scoresWritten} nilai ditulis.`,
  )
  emit('import-success', result)
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <DialogBody class="space-y-3">
      <template v-if="!importer.importResult.value">
        <FileDropzone
          accept=".xlsx"
          hint="Lembar isian yang sudah diisi (.xlsx, maksimal 2 MB)"
          placeholder="Pilih atau tarik file Excel (.xlsx)"
          :file-name="importer.selectedFile.value?.name ?? null"
          :disabled="importer.isPreviewing.value || importer.isImporting.value"
          clearable
          aria-label="Pilih lembar isian"
          @change="handleFileChange"
          @clear="importer.setFile(null)"
        />
        <Alert class="border-info/30 bg-info/10 text-info">
          <Info />
          <AlertTitle>Penting</AlertTitle>
          <AlertDescription class="text-info">
            Bisa pakai file yang diunduh dari RDM atau dari Unduh Template.
            Nilai yang ada di file akan menimpa nilai yang sudah tersimpan.
          </AlertDescription>
        </Alert>

        <div
          v-if="importer.isPreviewing.value"
          class="flex items-center gap-2 text-control text-muted-foreground"
        >
          <Loader2 class="size-4 animate-spin" />
          Memeriksa isi file...
        </div>

        <Alert
          v-if="importer.error.value"
          variant="destructive"
        >
          <AlertCircle class="size-4" />
          <AlertDescription>{{ importer.error.value }}</AlertDescription>
        </Alert>

        <RdmImportPreviewTable
          v-if="importer.preview.value"
          :preview="importer.preview.value"
        />
      </template>

      <Alert v-else>
        <CheckCircle2 class="size-4 text-success" />
        <AlertTitle>Impor Nilai Selesai</AlertTitle>
        <AlertDescription>
          {{ importer.importResult.value.itemsCreated }} penilaian dibuat,
          {{ importer.importResult.value.itemsUpdated }} diperbarui,
          {{ importer.importResult.value.scoresWritten }} nilai ditulis.
        </AlertDescription>
      </Alert>
    </DialogBody>

    <DialogFooter
      v-if="!importer.importResult.value"
      standard
      class="justify-between"
    >
      <Button
        type="button"
        variant="outline"
        :disabled="importer.isImporting.value || downloading"
        @click="downloadTemplate"
      >
        <Loader2
          v-if="downloading"
          class="animate-spin"
        />
        <Download v-else />
        Unduh Template
      </Button>
      <Button
        type="button"
        :disabled="!canConfirm"
        @click="handleConfirm"
      >
        <Loader2
          v-if="importer.isImporting.value"
          class="size-4 animate-spin"
        />
        {{ importer.isImporting.value ? 'Memproses...' : 'Mulai Impor' }}
      </Button>
    </DialogFooter>

    <DialogFooter
      v-else
      standard
    >
      <Button
        type="button"
        @click="emit('update:open', false)"
      >
        Tutup
      </Button>
    </DialogFooter>
  </div>
</template>
