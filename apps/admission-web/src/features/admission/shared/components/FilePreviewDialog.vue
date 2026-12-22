<script setup lang="ts">
import { formatBytes } from '@mts241alikhlash/web-shared/utils/format'
import { Download, FileText, RefreshCw } from '@lucide/vue'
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
import { Spinner } from '@mts241alikhlash/ui/spinner'
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { extractAdmissionBlobError } from '@/shared/error'
import { getFileBlob } from '../api/referenceApi'
import type { PreviewableFile } from '../types'

const props = defineProps<{
  open: boolean
  file: PreviewableFile | null
}>()

const emit = defineEmits<{ 'update:open': [value: boolean] }>()

const loading = ref(false)
const error = ref<string | null>(null)
const objectUrl = ref<string | null>(null)
const detectedMime = ref('')
let requestId = 0

const effectiveMime = computed(
  () => detectedMime.value || props.file?.mimeType || '',
)
const isImage = computed(() => effectiveMime.value.startsWith('image/'))
const isPdf = computed(() => effectiveMime.value === 'application/pdf')
const canPreview = computed(() => isImage.value || isPdf.value)

function revokePreview(): void {
  if (!objectUrl.value) return
  URL.revokeObjectURL(objectUrl.value)
  objectUrl.value = null
}

async function loadPreview(): Promise<void> {
  const current = props.file
  revokePreview()
  error.value = null
  detectedMime.value = current?.mimeType ?? ''
  if (!props.open || !current) return
  if (
    current.mimeType &&
    !current.mimeType.startsWith('image/') &&
    current.mimeType !== 'application/pdf'
  ) {
    return
  }
  const currentReq = ++requestId
  loading.value = true
  try {
    const blob = await getFileBlob(current.id)
    if (currentReq !== requestId || !props.open) return
    detectedMime.value = blob.type || current.mimeType || ''
    objectUrl.value = URL.createObjectURL(blob)
  } catch (err: unknown) {
    if (currentReq !== requestId) return
    error.value = await extractAdmissionBlobError(err, 'Gagal memuat berkas.')
  } finally {
    if (currentReq === requestId) loading.value = false
  }
}

async function downloadFile(): Promise<void> {
  const current = props.file
  if (!current) return
  try {
    const blob = await getFileBlob(current.id, true)
    const url = URL.createObjectURL(blob)
    const anchor = document.createElement('a')
    anchor.href = url
    anchor.download = current.originalName
    anchor.click()
    setTimeout(() => URL.revokeObjectURL(url), 0)
  } catch (err: unknown) {
    error.value = await extractAdmissionBlobError(
      err,
      'Gagal mengunduh berkas.',
    )
  }
}

watch(
  () => [props.open, props.file?.id, props.file?.mimeType] as const,
  ([isOpen]) => {
    if (!isOpen) {
      requestId += 1
      loading.value = false
      error.value = null
      revokePreview()
      return
    }
    void loadPreview()
  },
  { immediate: true },
)

onBeforeUnmount(() => {
  requestId += 1
  revokePreview()
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      class="sm:max-w-3xl"
    >
      <DialogHeader standard>
        <DialogTitle class="truncate">
          {{ file?.originalName ?? 'Pratinjau Berkas' }}
        </DialogTitle>
        <DialogDescription v-if="file?.sizeBytes">
          Ukuran berkas: {{ formatBytes(file.sizeBytes) }}
        </DialogDescription>
      </DialogHeader>

      <DialogBody>
        <div
          class="flex min-h-64 items-center justify-center rounded-md border bg-muted/30 p-4"
        >
          <div
            v-if="loading"
            class="flex items-center gap-2 text-muted-foreground"
          >
            <Spinner class="size-5" />
            <span>Memuat berkas...</span>
          </div>

          <div
            v-else-if="error"
            class="flex max-w-md flex-col items-center gap-3 text-center"
          >
            <Alert variant="destructive">
              <AlertDescription>{{ error }}</AlertDescription>
            </Alert>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="loadPreview"
            >
              <RefreshCw class="size-4" />
              Coba lagi
            </Button>
          </div>

          <img
            v-else-if="isImage && objectUrl"
            :src="objectUrl"
            :alt="file?.originalName ?? 'Pratinjau gambar'"
            class="max-h-[65vh] max-w-full rounded object-contain"
          />

          <iframe
            v-else-if="isPdf && objectUrl"
            :src="objectUrl"
            :title="file?.originalName ?? 'Pratinjau PDF'"
            class="h-[65vh] w-full rounded border-0 bg-background"
          />

          <div
            v-else-if="!canPreview && file"
            class="flex flex-col items-center gap-2 text-center text-muted-foreground"
          >
            <FileText class="size-10" />
            <p class="text-sm">
              Pratinjau tidak tersedia untuk tipe berkas ini.
            </p>
          </div>
        </div>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          @click="emit('update:open', false)"
        >
          Tutup
        </Button>
        <Button
          v-if="file"
          type="button"
          @click="downloadFile"
        >
          <Download class="size-4" />
          Unduh
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
