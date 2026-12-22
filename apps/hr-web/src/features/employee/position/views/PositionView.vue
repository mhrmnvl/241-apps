<script setup lang="ts">
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref } from 'vue'
import { Plus } from '@lucide/vue'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { extractErrorMessage } from '@/shared/api/errorMessage'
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
    ? extractErrorMessage(listQuery.error.value, 'Gagal memuat data jabatan.')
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
    formError.value = extractErrorMessage(
      error,
      'Gagal menyimpan data jabatan.',
    )
  }
}

async function handleDelete(item: Position, callbacks: DeleteActionCallbacks) {
  callbacks.setLoading(true)
  try {
    await deleteMutation.mutateAsync(item.id)
    toast.success('Data jabatan berhasil dihapus.')
    callbacks.closeAlert()
  } catch (error: unknown) {
    toast.error(extractErrorMessage(error, 'Gagal menghapus data jabatan.'))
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
  <div class="space-y-6 px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Daftar Jabatan</CardTitle>
        <Button
          v-if="can('positions.create')"
          type="button"
          size="sm"
          @click="openCreate"
        >
          <Plus class="size-4" />
          Tambah Jabatan
        </Button>
      </CardHeader>

      <CardContent variant="standard">
        <div class="space-y-4">
          <Alert
            v-if="loadError"
            variant="destructive"
          >
            <AlertTitle>Gagal Memuat Data</AlertTitle>
            <AlertDescription class="flex items-center justify-between gap-4">
              <span>{{ loadError }}</span>
              <Button
                type="button"
                variant="outline"
                size="sm"
                @click="void listQuery.refetch()"
              >
                Coba Lagi
              </Button>
            </AlertDescription>
          </Alert>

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
      </CardContent>
    </Card>

    <PositionFormDialog
      v-if="can('positions.create') || can('positions.update')"
      v-model:open="dialogOpen"
      :initial-data="editingItem"
      :is-saving="isSaving"
      :error-message="formError"
      @submit="handleSubmit"
    />
  </div>
</template>
