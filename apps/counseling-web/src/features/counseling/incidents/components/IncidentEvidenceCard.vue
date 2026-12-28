<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ConfirmDialog } from '@mts241alikhlash/ui'
import { downloadBlob } from '@mts241alikhlash/web-shared/utils/download'
import { computed, ref } from 'vue'
import { Download, FileText, Trash2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { toast } from 'vue-sonner'
import { counselingClient, unwrapBlob } from '@/shared/api/clients'
import { useCounselingAttachment } from '@/shared/api/useCounselingAttachment'
import type { IncidentEvidence } from '../types'

const props = defineProps<{
  evidence: IncidentEvidence
  canDelete: boolean
  deleting?: boolean
}>()

const emit = defineEmits<{
  delete: [evidenceId: string]
}>()

const confirmOpen = ref(false)
const downloading = ref(false)

const isImage = computed(() =>
  props.evidence.attachment.mimeType.startsWith('image/'),
)

const { url, loading, error } = useCounselingAttachment(() =>
  isImage.value ? props.evidence.attachment.id : null,
)

const formattedSize = computed(() => {
  const bytes = props.evidence.attachment.sizeBytes
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
})

async function handleDownload() {
  downloading.value = true
  try {
    const blob = await unwrapBlob(
      counselingClient.GET('/counseling-attachments/{id}/content', {
        params: {
          path: { id: props.evidence.attachment.id },
          query: { download: true },
        },
        parseAs: 'blob',
      }),
    )
    downloadBlob(blob, props.evidence.attachment.originalName)
  } catch (err: unknown) {
    toast.error(readServiceError(err, 'Gagal mengunduh berkas bukti.'))
  } finally {
    downloading.value = false
  }
}

function confirmDelete() {
  confirmOpen.value = false
  emit('delete', props.evidence.id)
}
</script>

<template>
  <div class="flex flex-col justify-between gap-3 rounded-md border p-3">
    <div class="space-y-2">
      <div
        v-if="isImage"
        class="flex h-40 items-center justify-center overflow-hidden rounded-md border bg-muted/30"
      >
        <Skeleton
          v-if="loading"
          class="size-full"
        />
        <img
          v-else-if="url"
          :src="url"
          :alt="evidence.caption || evidence.attachment.originalName"
          class="size-full object-cover"
        />
        <span
          v-else
          class="px-3 text-center text-xs text-destructive"
        >
          {{ error || 'Pratinjau tidak tersedia.' }}
        </span>
      </div>

      <div
        v-else
        class="flex h-40 flex-col items-center justify-center gap-2 rounded-md border bg-muted/30 p-3 text-center"
      >
        <FileText
          class="size-8 text-muted-foreground"
          aria-hidden="true"
        />
        <span class="line-clamp-2 text-xs font-medium break-all">
          {{ evidence.attachment.originalName }}
        </span>
      </div>

      <div class="space-y-0.5">
        <p class="truncate text-sm font-medium">
          {{ evidence.caption || evidence.attachment.originalName }}
        </p>
        <p class="text-xs text-muted-foreground tabular-nums">
          {{ evidence.attachment.originalName }} · {{ formattedSize }}
        </p>
      </div>
    </div>

    <div class="flex items-center justify-between gap-2">
      <Button
        type="button"
        variant="outline"
        size="sm"
        :disabled="downloading"
        @click="handleDownload"
      >
        <Download aria-hidden="true" />
        {{ downloading ? 'Mengunduh...' : 'Unduh' }}
      </Button>

      <Button
        v-if="canDelete"
        type="button"
        variant="ghost"
        size="sm"
        class="text-destructive hover:bg-destructive-soft hover:text-destructive"
        :disabled="deleting"
        @click="confirmOpen = true"
      >
        <Trash2 aria-hidden="true" />
        Hapus
      </Button>
    </div>

    <ConfirmDialog
      v-model:open="confirmOpen"
      title="Hapus bukti insiden?"
      :description="`Berkas “${evidence.attachment.originalName}” akan dihapus dari catatan insiden ini.`"
      confirm-label="Hapus"
      destructive
      @confirm="confirmDelete"
    />
  </div>
</template>
