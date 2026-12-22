<script setup lang="ts">
import { formatBytes } from '@mts241alikhlash/web-shared/utils/format'
import { ref } from 'vue'
import {
  Download,
  FileCode,
  FileText,
  Film,
  ImageIcon,
  Trash2,
} from '@lucide/vue'
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button } from '@mts241alikhlash/ui/button'
import type { FileItem } from '../types'

defineProps<{
  files: FileItem[]
  isLoading: boolean
  isDeleting: boolean
  canDelete: boolean
}>()

const emit = defineEmits<{
  delete: [file: FileItem]
}>()

const pendingDelete = ref<FileItem | null>(null)
const confirmOpen = ref(false)

function requestDelete(file: FileItem) {
  pendingDelete.value = file
  confirmOpen.value = true
}

function getFileIcon(mimeType: string) {
  if (mimeType.startsWith('image/')) return ImageIcon
  if (mimeType.startsWith('video/')) return Film
  if (
    mimeType.includes('pdf') ||
    mimeType.includes('word') ||
    mimeType.includes('document')
  ) {
    return FileText
  }
  return FileCode
}

function getMimeSubtype(mimeType: string): string {
  return mimeType.split('/')[1]?.toUpperCase() ?? mimeType.toUpperCase()
}

function confirmDelete() {
  if (!pendingDelete.value) return
  const target = pendingDelete.value
  confirmOpen.value = false
  pendingDelete.value = null
  emit('delete', target)
}
</script>

<template>
  <div>
    <div
      v-if="isLoading && files.length === 0"
      class="py-12 text-center text-sm text-muted-foreground"
    >
      Memuat berkas...
    </div>
    <div
      v-else-if="files.length === 0"
      class="py-12 text-center text-sm text-muted-foreground"
    >
      Belum ada berkas terunggah.
    </div>
    <div
      v-else
      class="grid gap-4 sm:grid-cols-2"
    >
      <div
        v-for="file in files"
        :key="file.id"
        class="flex items-center justify-between rounded-xl border bg-card p-4 transition-shadow hover:shadow-sm"
      >
        <div class="flex min-w-0 items-center gap-3">
          <div class="shrink-0 rounded-lg bg-primary/10 p-2 text-primary">
            <component
              :is="getFileIcon(file.mimeType)"
              class="size-6"
            />
          </div>
          <div class="min-w-0">
            <span
              class="block break-words text-sm font-medium"
              :title="file.originalName"
            >
              {{ file.originalName }}
            </span>
            <span class="block text-xs text-muted-foreground">
              {{ formatBytes(file.sizeBytes) }} &bull;
              {{ getMimeSubtype(file.mimeType) }}
            </span>
          </div>
        </div>

        <div class="flex shrink-0 items-center gap-1">
          <Button
            variant="ghost"
            size="icon"
            as-child
          >
            <a
              :href="file.url"
              target="_blank"
              rel="noopener noreferrer"
              aria-label="Unduh berkas"
            >
              <Download class="size-4 text-muted-foreground" />
            </a>
          </Button>
          <Button
            v-if="canDelete"
            type="button"
            variant="ghost"
            size="icon"
            aria-label="Hapus berkas"
            :disabled="isDeleting"
            @click="requestDelete(file)"
          >
            <Trash2 class="size-4 text-destructive/80 hover:text-destructive" />
          </Button>
        </div>
      </div>
    </div>

    <AlertDialog v-model:open="confirmOpen">
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Hapus Berkas</AlertDialogTitle>
          <AlertDialogDescription>
            Apakah Anda yakin ingin menghapus berkas "{{
              pendingDelete?.originalName
            }}" secara permanen?
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel :disabled="isDeleting">Batal</AlertDialogCancel>
          <Button
            type="button"
            variant="destructive"
            data-testid="confirm-delete-file-button"
            :disabled="isDeleting"
            @click="confirmDelete"
          >
            Hapus
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  </div>
</template>
