<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref } from 'vue'
import { Plus } from '@lucide/vue'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { createPositionColumns } from '../components/positionColumns'
import PositionFormDialog from '../components/PositionFormDialog.vue'
import { usePositions } from '../composables/usePositions'
import type { CreatePositionInput, Position } from '../types'

const { can } = useRoleGuard()
const {
  page,
  pageSize,
  search,
  listQuery,
  createMutation,
  updateMutation,
  deleteMutation,
} = usePositions()

const dialogOpen = ref(false)
const editingItem = ref<Position | null>(null)
const formError = ref<string | null>(null)

const items = computed(() => listQuery.data.value?.data ?? [])
const totalItems = computed(() => listQuery.data.value?.meta.total ?? 0)
const isSaving = computed(
  () => createMutation.isPending.value || updateMutation.isPending.value,
)
const loadError = computed(() =>
  listQuery.isError.value
    ? readServiceError(listQuery.error.value, 'Gagal memuat data jabatan.')
    : null,
)

function openCreate() {
  editingItem.value = null
  formError.value = null
  dialogOpen.value = true
}

function openEdit(item: Position) {
  editingItem.value = item
  formError.value = null
  dialogOpen.value = true
}

async function handleSubmit(payload: CreatePositionInput) {
  formError.value = null
  try {
    if (editingItem.value) {
      await updateMutation.mutateAsync({
        id: editingItem.value.id,
        data: payload,
      })
      toast.success('Data jabatan berhasil diperbarui.')
    } else {
      await createMutation.mutateAsync(payload)
      toast.success('Data jabatan berhasil dibuat.')
    }
    dialogOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(error, 'Gagal menyimpan data jabatan.')
  }
}

async function handleDelete(item: Position, callbacks: DeleteActionCallbacks) {
  callbacks.setLoading(true)
  try {
    await deleteMutation.mutateAsync(item.id)
    toast.success('Data jabatan berhasil dihapus.')
    callbacks.closeAlert()
  } catch (error: unknown) {
    toast.error(readServiceError(error, 'Gagal menghapus data jabatan.'))
  } finally {
    callbacks.setLoading(false)
  }
}

const columns = computed(() =>
  createPositionColumns({
    canUpdate: can('positions.update'),
    canDelete: can('positions.delete'),
    onEdit: openEdit,
    onDelete: handleDelete,
  }),
)
</script>

<template>
  <PageCard title="Daftar Jabatan">
    <template #actions>
      <Button
        v-if="can('positions.create')"
        type="button"
        size="sm"
        @click="openCreate"
      >
        <Plus class="size-4" />
        Tambah Jabatan
      </Button>
    </template>

    <div class="space-y-4">
      <ServiceUnavailable
        v-if="loadError"
        :message="loadError"
        :retry="() => void listQuery.refetch()"
        :is-retrying="listQuery.isFetching.value"
      />

      <DataTable
        v-else
        mobile="cards"
        :columns="columns"
        :data="items"
        :is-loading="listQuery.isPending.value"
        :total-items="totalItems"
        :page="page"
        :page-size="pageSize"
        item-label="jabatan"
        @update:page="page = $event"
        @update:page-size="
          (next) => {
            pageSize = next
            page = 1
          }
        "
      >
        <template #header-right>
          <SearchInput
            :model-value="search"
            label="Cari jabatan"
            @update:model-value="
              (next) => {
                search = next ?? ''
                page = 1
              }
            "
          />
        </template>
        <template #empty>
          <DataTableEmpty message="Belum ada data jabatan terdaftar." />
        </template>
      </DataTable>
    </div>

    <template #dialogs>
      <PositionFormDialog
        v-if="can('positions.create') || can('positions.update')"
        v-model:open="dialogOpen"
        :initial-data="editingItem"
        :is-saving="isSaving"
        :error-message="formError"
        @submit="handleSubmit"
      />
    </template>
  </PageCard>
</template>
