<script setup lang="ts">
import { formatBytes } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { Download, FileText, Trash2 } from '@lucide/vue'
import {
  AlertDialog,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { toast } from 'vue-sonner'
import { counselingClient, unwrapBlob } from '@/shared/api/clients'
import AuthenticatedAssetImage from '@/shared/components/AuthenticatedAssetImage.vue'
import { extractCounselingError } from '@/shared/format'
import { ACTIVITY_DOC_TYPE_LABELS } from '@/shared/labels'
import type { ActivityDocument } from '../types'

const props = defineProps<{
  document: ActivityDocument
  canManage: boolean
  deleting?: boolean
}>()

const emit = defineEmits<{
  delete: [docId: string]
}>()

const confirmOpen = ref(false)
const downloading = ref(false)

const isImage = computed(() =>
  props.document.attachment.mimeType.startsWith('image/'),
)

async function handleDownload() {
  downloading.value = true
  try {
    const blob = await unwrapBlob(
      counselingClient.GET('/counseling-attachments/{id}/content', {
        params: {
          path: { id: props.document.attachment.id },
          query: { download: true },
        },
        parseAs: 'blob',
      }),
    )
    const objectUrl = URL.createObjectURL(blob)
    const link = window.document.createElement('a')
    link.href = objectUrl
    link.download = props.document.attachment.originalName
    window.document.body.appendChild(link)
    link.click()
    link.remove()
    URL.revokeObjectURL(objectUrl)
  } catch (err: unknown) {
    toast.error(extractCounselingError(err, 'Gagal mengunduh dokumen.'))
  } finally {
    downloading.value = false
  }
}

function confirmDelete() {
  confirmOpen.value = false
  emit('delete', props.document.id)
}
</script>

<template>
  <div class="flex flex-col justify-between gap-3 rounded-md border p-3">
    <div class="space-y-2">
      <div
        v-if="isImage"
        class="flex h-36 items-center justify-center overflow-hidden rounded-md border bg-muted/30"
      >
        <AuthenticatedAssetImage
          :attachment-id="document.attachment.id"
          :alt="document.title"
          img-class="size-full object-cover"
          fallback-text="Pratinjau tidak tersedia."
          show-loading
        />
      </div>

      <div
        v-else
        class="flex h-36 flex-col items-center justify-center gap-2 rounded-md border bg-muted/30 p-3 text-center"
      >
        <FileText
          class="size-8 text-muted-foreground"
          aria-hidden="true"
        />
        <span class="line-clamp-2 text-xs font-medium break-all">
          {{ document.attachment.originalName }}
        </span>
      </div>

      <div class="space-y-1">
        <Badge variant="secondary">
          {{ ACTIVITY_DOC_TYPE_LABELS[document.docType] }}
        </Badge>
        <p class="truncate text-sm font-medium">{{ document.title }}</p>
        <p
          v-if="document.notes"
          class="line-clamp-2 text-xs text-muted-foreground"
        >
          {{ document.notes }}
        </p>
        <p class="text-xs text-muted-foreground tabular-nums">
          {{ document.attachment.originalName }} ·
          {{ formatBytes(document.attachment.sizeBytes) }}
        </p>
      </div>
    </div>

    <div class="flex items-center justify-between gap-2">
      <Button
        type="button"
        variant="outline"
        size="sm"
        data-testid="download-activity-doc-button"
        :disabled="downloading"
        @click="() => void handleDownload()"
      >
        <Download aria-hidden="true" />
        {{ downloading ? 'Mengunduh...' : 'Unduh' }}
      </Button>

      <Button
        v-if="canManage"
        type="button"
        variant="ghost"
        size="sm"
        data-testid="delete-activity-doc-button"
        class="text-destructive hover:bg-destructive/10 hover:text-destructive"
        :disabled="deleting"
        @click="confirmOpen = true"
      >
        <Trash2 aria-hidden="true" />
        Hapus
      </Button>
    </div>

    <AlertDialog v-model:open="confirmOpen">
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Hapus dokumen kegiatan?</AlertDialogTitle>
          <AlertDialogDescription>
            Dokumen "{{ document.title }}" akan dihapus dari arsip kegiatan ini.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <Button
            type="button"
            variant="outline"
            @click="confirmOpen = false"
          >
            Batal
          </Button>
          <Button
            type="button"
            variant="destructive"
            @click="confirmDelete"
          >
            Hapus
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  </div>
</template>
