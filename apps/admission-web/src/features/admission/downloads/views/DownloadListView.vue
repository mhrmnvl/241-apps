<script setup lang="ts">
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable } from '@mts241alikhlash/ui'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import { extractAdmissionError } from '@/shared/error'
import { buildDownloadColumns } from '../components/DownloadColumns'
import DownloadFormDialog from '../components/DownloadFormDialog.vue'
import { useDownloadList } from '../composables/useDownloadList'
import type { DownloadAdminDto, DownloadSavePayload } from '../types'

const { can } = useRoleGuard()
const canCreate = computed(() => can('admission-downloads.create'))
const canUpdate = computed(() => can('admission-downloads.update'))
const canDelete = computed(() => can('admission-downloads.delete'))

const {
  downloadsQuery,
  saveDownload,
  isSaving,
  removeDownload,
  isDeleting,
  reorderDownloads,
} = useDownloadList()

const isFormOpen = ref(false)
const editing = ref<DownloadAdminDto | null>(null)
const pendingDelete = ref<DownloadAdminDto | null>(null)
const rows = computed(() => downloadsQuery.data.value ?? [])

async function move(index: number, step: -1 | 1): Promise<void> {
  const list = [...rows.value]
  const target = index + step
  if (target < 0 || target >= list.length) return
  const current = list[index]
  const neighbor = list[target]
  if (!current || !neighbor) return
  list[index] = neighbor
  list[target] = current
  await reorderDownloads(list.map((item) => item.id))
}

const columns = computed(() =>
  buildDownloadColumns({
    total: rows.value.length,
    canUpdate: canUpdate.value,
    canDelete: canDelete.value,
    onMove: (index, step) => void move(index, step),
    onEdit: (item) => {
      editing.value = item
      isFormOpen.value = true
    },
    onDelete: (item) => {
      pendingDelete.value = item
    },
  }),
)

const loadError = computed(() =>
  downloadsQuery.isError.value
    ? extractAdmissionError(
        downloadsQuery.error.value,
        'Gagal memuat daftar berkas unduhan.',
      )
    : null,
)

async function handleSave(payload: DownloadSavePayload): Promise<void> {
  await saveDownload(editing.value?.id ?? null, payload)
  isFormOpen.value = false
}

async function confirmDelete(): Promise<void> {
  if (!pendingDelete.value) return
  await removeDownload(pendingDelete.value.id)
  pendingDelete.value = null
}
</script>

<template>
  <div class="space-y-4 p-4 sm:p-6">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-xl font-semibold">Berkas Unduhan</h1>
        <p class="text-sm text-muted-foreground">
          Kelola brosur dan formulir PDF yang tersedia di halaman depan PPDB.
        </p>
      </div>
      <Button
        v-if="canCreate"
        @click="
          () => {
            editing = null
            isFormOpen = true
          }
        "
      >
        <Plus class="size-4" />
        Tambah Berkas
      </Button>
    </div>

    <div
      v-if="loadError"
      role="alert"
      class="space-y-3 rounded-md border border-destructive/30 bg-destructive/5 p-4"
    >
      <p class="text-control text-destructive">{{ loadError }}</p>
      <Button
        variant="outline"
        size="sm"
        @click="downloadsQuery.refetch()"
      >
        Coba lagi
      </Button>
    </div>

    <DataTable
      v-else
      :columns="columns"
      :data="rows"
      :is-loading="downloadsQuery.isLoading.value"
      hide-pagination
      mobile="cards"
      item-label="berkas unduhan"
    />

    <DownloadFormDialog
      v-model:open="isFormOpen"
      :item="editing"
      :is-saving="isSaving"
      @save="handleSave"
    />

    <AlertDialog
      :open="pendingDelete !== null"
      @update:open="!$event && (pendingDelete = null)"
    >
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Hapus berkas?</AlertDialogTitle>
          <AlertDialogDescription>
            Berkas "{{ pendingDelete?.title }}" akan dihapus permanen dan tidak
            bisa diunduh lagi dari halaman depan.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel :disabled="isDeleting">Batal</AlertDialogCancel>
          <AlertDialogAction
            :disabled="isDeleting"
            @click="confirmDelete"
          >
            Hapus
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  </div>
</template>
