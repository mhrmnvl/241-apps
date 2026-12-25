<script setup lang="ts">
import { computed, ref } from 'vue'
import { AlertCircle, RefreshCw, X } from '@lucide/vue'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  FileDropzone,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { createFileColumns } from '../components/fileColumns'
import { useFiles } from '../composables/useFiles'
import type { FileItem, FileUsageReference } from '../types'
import { fileUsageReferences, usageLabel } from '../utils/fileUsage'

const MAX_FILE_BYTES = 5 * 1024 * 1024

const { can } = useRoleGuard()
const canCreate = computed(() => can('files.create'))
const canDelete = computed(() => can('files.delete'))

const {
  files,
  isLoading,
  isFetching,
  errorMessage,
  isUploading,
  refetch,
  uploadFile,
  deleteFile,
} = useFiles()

const conflictFileName = ref<string | null>(null)
const conflictReferences = ref<FileUsageReference[]>([])

function clearConflict() {
  conflictFileName.value = null
  conflictReferences.value = []
}

async function handleRefresh() {
  clearConflict()
  await refetch()
}

async function handleUpload(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (!file) return
  if (file.size > MAX_FILE_BYTES) {
    toast.error('Ukuran berkas melebihi batas maksimal 5 MB.')
    return
  }
  clearConflict()
  try {
    await uploadFile(file)
    toast.success('Berkas berhasil diunggah.')
  } catch (error: unknown) {
    toast.error(readServiceError(error, 'Gagal mengunggah berkas.'))
  }
}

async function handleDelete(file: FileItem) {
  clearConflict()
  try {
    await deleteFile(file.id)
    toast.success('Berkas berhasil dihapus.')
  } catch (error: unknown) {
    const references = fileUsageReferences(error)
    if (references.length > 0) {
      conflictFileName.value = file.originalName
      conflictReferences.value = references
    }
    toast.error(readServiceError(error, 'Gagal menghapus berkas.'))
  }
}

const columns = computed(() =>
  createFileColumns({ canDelete: canDelete.value, onDelete: handleDelete }),
)
</script>

<template>
  <PageCard title="Berkas & Dokumen">
    <template #actions>
      <Button
        type="button"
        variant="outline"
        class="shrink-0"
        :disabled="isFetching"
        @click="handleRefresh"
      >
        <RefreshCw
          class="size-4"
          :class="{ 'animate-spin': isFetching }"
        />
        Muat Ulang
      </Button>
    </template>

    <Alert
      v-if="conflictReferences.length > 0"
      data-testid="file-in-use-alert"
      variant="destructive"
    >
      <AlertCircle class="size-4" />
      <AlertTitle class="flex items-center justify-between gap-2">
        <span>Berkas Sedang Digunakan</span>
        <Button
          type="button"
          variant="ghost"
          size="icon"
          aria-label="Tutup peringatan"
          @click="clearConflict"
        >
          <X class="size-4" />
        </Button>
      </AlertTitle>
      <AlertDescription class="space-y-2">
        <p>
          Berkas "{{ conflictFileName }}" tidak dapat dihapus karena masih
          dirujuk oleh konten aktif berikut:
        </p>
        <ul class="list-disc space-y-1 pl-4">
          <li
            v-for="item in conflictReferences"
            :key="usageLabel(item)"
            class="flex flex-wrap items-center gap-2"
          >
            <span>{{ usageLabel(item) }}</span>
            <Badge
              v-if="item.isPublic"
              variant="outline"
            >
              Publik
            </Badge>
          </li>
        </ul>
      </AlertDescription>
    </Alert>

    <FileDropzone
      v-if="canCreate"
      data-testid="file-upload-dropzone"
      accept=".jpg,.jpeg,.png,.webp,.gif,.pdf"
      hint="JPG, PNG, WebP, GIF, atau PDF, maksimal 5 MB"
      :placeholder="
        isUploading ? 'Mengunggah...' : 'Klik atau tarik berkas ke sini'
      "
      :disabled="isUploading"
      aria-label="Pilih berkas"
      @change="handleUpload"
    />

    <ServiceUnavailable
      v-if="errorMessage"
      subject="Daftar berkas"
      :message="errorMessage"
      :retry="handleRefresh"
      :is-retrying="isFetching"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="files"
      :is-loading="isLoading"
      item-label="berkas"
    >
      <template #empty>
        <DataTableEmpty message="Belum ada berkas terunggah." />
      </template>
    </DataTable>
  </PageCard>
</template>
