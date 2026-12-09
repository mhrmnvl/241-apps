<script setup lang="ts">
import { computed } from 'vue'
import { Download, ExternalLink, FileText, RefreshCw } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'

const props = withDefaults(
  defineProps<{
    hasFile: boolean
    objectUrl: string | null
    mimeType?: string | null
    fileName?: string | null
    fileSizeBytes?: number | null
    loading?: boolean
    error?: boolean
    compact?: boolean
    showHeader?: boolean
    emptyTitle?: string
    emptyDescription?: string
    errorDescription?: string
    imageTestId?: string
    pdfTestId?: string
    downloadTestId?: string
  }>(),
  {
    mimeType: null,
    fileName: null,
    fileSizeBytes: null,
    loading: false,
    error: false,
    compact: false,
    showHeader: true,
    emptyTitle: 'Belum ada berkas scan',
    emptyDescription:
      'Surat masuk ini belum memiliki lampiran berkas scan digital.',
    errorDescription: 'Pratinjau berkas scan tidak dapat dimuat.',
    imageTestId: 'scan-preview-image',
    pdfTestId: 'scan-preview-pdf',
    downloadTestId: 'scan-preview-download',
  },
)

const emit = defineEmits<{
  reload: []
  download: []
}>()

const isImageFile = computed(() =>
  Boolean(props.mimeType?.startsWith('image/')),
)
const isPdfFile = computed(() => props.mimeType === 'application/pdf')

const formattedSize = computed(() => {
  const bytes = props.fileSizeBytes
  if (!bytes || bytes <= 0) return ''
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
})
</script>

<template>
  <div class="space-y-3">
    <template v-if="hasFile">
      <div
        v-if="showHeader"
        class="flex flex-wrap items-center justify-between gap-2"
      >
        <p class="text-control text-muted-foreground">
          <span class="font-medium text-foreground">{{
            fileName || 'Berkas scan'
          }}</span>
          <span v-if="formattedSize"> · {{ formattedSize }}</span>
        </p>

        <div class="flex flex-wrap items-center gap-2">
          <Button
            v-if="objectUrl && isPdfFile"
            variant="outline"
            as-child
          >
            <a
              :href="objectUrl"
              target="_blank"
              rel="noopener noreferrer"
            >
              <ExternalLink aria-hidden="true" />
              Buka PDF
            </a>
          </Button>
          <Button
            type="button"
            variant="outline"
            :data-testid="downloadTestId"
            @click="emit('download')"
          >
            <Download aria-hidden="true" />
            Unduh
          </Button>
        </div>
      </div>

      <Skeleton
        v-if="loading"
        :class="compact ? 'h-64 w-full' : 'h-72 w-full'"
      />

      <Alert
        v-else-if="error"
        variant="destructive"
        role="alert"
      >
        <AlertTitle>Gagal memuat pratinjau berkas</AlertTitle>
        <AlertDescription
          class="flex flex-wrap items-center justify-between gap-2"
        >
          <span>{{ errorDescription }}</span>
          <Button
            type="button"
            variant="outline"
            @click="emit('reload')"
          >
            <RefreshCw aria-hidden="true" />
            Muat Ulang
          </Button>
        </AlertDescription>
      </Alert>

      <img
        v-else-if="objectUrl && isImageFile"
        :src="objectUrl"
        :alt="fileName || 'Scan surat masuk'"
        :data-testid="imageTestId"
        :class="
          compact
            ? 'mx-auto max-h-96 w-full rounded-md border bg-muted/20 object-contain'
            : 'mx-auto max-h-[32rem] w-full rounded-md border bg-muted/20 object-contain'
        "
      />

      <iframe
        v-else-if="objectUrl && isPdfFile"
        :src="objectUrl"
        :title="fileName || 'Pratinjau PDF surat masuk'"
        :data-testid="pdfTestId"
        :class="
          compact
            ? 'h-96 w-full rounded-md border'
            : 'h-[32rem] w-full rounded-md border'
        "
      />

      <p
        v-else
        class="text-control text-muted-foreground"
      >
        Pratinjau tidak tersedia untuk format berkas ini. Gunakan tombol Unduh
        untuk membuka berkas.
      </p>
    </template>

    <Empty v-else>
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <FileText aria-hidden="true" />
        </EmptyMedia>
        <EmptyTitle>{{ emptyTitle }}</EmptyTitle>
        <EmptyDescription>{{ emptyDescription }}</EmptyDescription>
      </EmptyHeader>
    </Empty>
  </div>
</template>
