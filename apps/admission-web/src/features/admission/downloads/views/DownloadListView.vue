<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  ConfirmDialog,
  DataTable,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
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
    ? readServiceError(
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
  <PageCard title="Berkas Unduhan">
    <template #actions>
      <Button
        v-if="canCreate"
        class="shrink-0"
        @click="((editing = null), (isFormOpen = true))"
      >
        <Plus class="size-4" />
        Tambah Berkas
      </Button>
    </template>

    <ServiceUnavailable
      v-if="loadError"
      :message="loadError"
      :retry="() => void downloadsQuery.refetch()"
      :is-retrying="downloadsQuery.isFetching.value"
    />
    <DataTable
      v-else
      :columns="columns"
      :data="rows"
      :is-loading="downloadsQuery.isLoading.value"
      hide-pagination
      mobile="cards"
      item-label="berkas unduhan"
    />

    <template #dialogs>
      <DownloadFormDialog
        v-model:open="isFormOpen"
        :item="editing"
        :is-saving="isSaving"
        @save="handleSave"
      />
      <ConfirmDialog
        :open="pendingDelete !== null"
        title="Hapus berkas?"
        :description="`Berkas “${pendingDelete?.title ?? ''}” akan dihapus permanen dan tidak bisa diunduh lagi dari halaman depan.`"
        confirm-label="Hapus"
        :busy="isDeleting"
        destructive
        @update:open="!$event && (pendingDelete = null)"
        @confirm="confirmDelete"
      />
    </template>
  </PageCard>
</template>
