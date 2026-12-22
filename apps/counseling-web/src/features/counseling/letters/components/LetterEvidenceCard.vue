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
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { Label } from '@mts241alikhlash/ui/label'
import { toast } from 'vue-sonner'
import { counselingClient, unwrapBlob } from '@/shared/api/clients'
import AuthenticatedAssetImage from '@/shared/components/AuthenticatedAssetImage.vue'
import { extractCounselingError } from '@/shared/format'
import type { LetterAttachment } from '../types'

const props = defineProps<{
  item: LetterAttachment
  canEdit: boolean
  busy?: boolean
}>()

const emit = defineEmits<{
  togglePrint: [payload: { entryId: string; includeInPrint: boolean }]
  delete: [entryId: string]
}>()

const confirmOpen = ref(false)
const downloading = ref(false)

const isImage = computed(() =>
  props.item.attachment.mimeType.startsWith('image/'),
)

async function handleDownload() {
  downloading.value = true
  try {
    const blob = await unwrapBlob(
      counselingClient.GET('/counseling-attachments/{id}/content', {
        params: {
          path: { id: props.item.attachment.id },
          query: { download: true },
        },
        parseAs: 'blob',
      }),
    )
    const objectUrl = URL.createObjectURL(blob)
    const link = document.createElement('a')
    link.href = objectUrl
    link.download = props.item.attachment.originalName
    document.body.appendChild(link)
    link.click()
    link.remove()
    URL.revokeObjectURL(objectUrl)
  } catch (err: unknown) {
    toast.error(extractCounselingError(err, 'Gagal mengunduh lampiran.'))
  } finally {
    downloading.value = false
  }
}

function confirmDelete() {
  confirmOpen.value = false
  emit('delete', props.item.id)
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
          :attachment-id="item.attachment.id"
          :alt="item.label"
          img-class="size-full object-cover"
          fallback-text="Pratinjau tidak tersedia"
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
          {{ item.attachment.originalName }}
        </span>
      </div>

      <div class="space-y-1">
        <div class="flex flex-wrap items-center gap-1">
          <Badge
            v-if="item.sourceIncidentEvidenceId"
            variant="info"
          >
            Bukti Insiden
          </Badge>
          <Badge :variant="item.includeInPrint ? 'success' : 'secondary'">
            {{ item.includeInPrint ? 'Ikut Cetak' : 'Arsip Saja' }}
          </Badge>
        </div>
        <p class="truncate text-sm font-medium">{{ item.label }}</p>
        <p class="text-xs text-muted-foreground tabular-nums">
          {{ item.attachment.originalName }} ·
          {{ formatBytes(item.attachment.sizeBytes) }}
        </p>
      </div>

      <Label
        v-if="canEdit"
        class="flex cursor-pointer items-center gap-2 text-xs font-normal"
      >
        <Checkbox
          :model-value="item.includeInPrint"
          :disabled="busy"
          @update:model-value="
            emit('togglePrint', {
              entryId: item.id,
              includeInPrint: Boolean($event),
            })
          "
        />
        <span>Sertakan di halaman lampiran cetak</span>
      </Label>
    </div>

    <div class="flex items-center justify-between gap-2">
      <Button
        type="button"
        variant="outline"
        size="sm"
        :disabled="downloading"
        @click="() => void handleDownload()"
      >
        <Download aria-hidden="true" />
        {{ downloading ? 'Mengunduh...' : 'Unduh' }}
      </Button>

      <Button
        v-if="canEdit"
        type="button"
        variant="ghost"
        size="sm"
        class="text-destructive hover:bg-destructive/10 hover:text-destructive"
        :disabled="busy"
        @click="confirmOpen = true"
      >
        <Trash2 aria-hidden="true" />
        Hapus
      </Button>
    </div>

    <AlertDialog v-model:open="confirmOpen">
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Hapus lampiran surat?</AlertDialogTitle>
          <AlertDialogDescription>
            Lampiran "{{ item.label }}" akan dilepas dari surat ini.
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
