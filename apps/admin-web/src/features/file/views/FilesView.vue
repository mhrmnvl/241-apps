<script setup lang="ts">
import { computed, ref } from 'vue'
import { AlertCircle, RefreshCw, X } from '@lucide/vue'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import FileListGrid from '../components/FileListGrid.vue'
import FileUploadDropzone from '../components/FileUploadDropzone.vue'
import { useFiles } from '../composables/useFiles'
import type { FileItem, FileUsageReference } from '../types'
import { fileUsageReferences, usageLabel } from '../utils/fileUsage'

const { can } = useRoleGuard()
const canCreate = computed(() => can('files.create'))
const canDelete = computed(() => can('files.delete'))

const {
  files,
  isLoading,
  isFetching,
  isError,
  isUploading,
  isDeleting,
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

async function handleUpload(file: File) {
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
</script>

<template>
  <div class="space-y-6 p-4 sm:p-6">
    <div class="flex flex-wrap items-center justify-between gap-4">
      <div>
        <h1 class="text-2xl font-semibold tracking-tight">
          Berkas &amp; Dokumen
        </h1>
        <p class="mt-1 text-sm text-muted-foreground">
          Unggah dan kelola dokumen unit sekolah, arsip yayasan, dan aset media.
        </p>
      </div>
      <Button
        type="button"
        variant="outline"
        :disabled="isFetching"
        @click="handleRefresh"
      >
        <RefreshCw
          class="size-4"
          :class="{ 'animate-spin': isFetching }"
        />
        Refresh
      </Button>
    </div>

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

    <Alert
      v-if="isError"
      variant="destructive"
    >
      <AlertCircle class="size-4" />
      <AlertTitle>Gagal Memuat Daftar Berkas</AlertTitle>
      <AlertDescription>
        Terjadi kendala saat mengambil daftar berkas. Silakan tekan Refresh.
      </AlertDescription>
    </Alert>

    <div
      class="grid gap-6"
      :class="canCreate ? 'md:grid-cols-3' : 'grid-cols-1'"
    >
      <FileUploadDropzone
        v-if="canCreate"
        class="md:col-span-1"
        :is-uploading="isUploading"
        @upload="handleUpload"
      />

      <Card
        gap="none"
        class="overflow-hidden"
        :class="canCreate ? 'md:col-span-2' : ''"
      >
        <CardHeader standard>
          <CardTitle size="md">Semua Berkas Terunggah</CardTitle>
        </CardHeader>
        <CardContent variant="standard">
          <FileListGrid
            :files="files"
            :is-loading="isLoading"
            :is-deleting="isDeleting"
            :can-delete="canDelete"
            @delete="handleDelete"
          />
        </CardContent>
      </Card>
    </div>
  </div>
</template>
