<script setup lang="ts">
import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
} from '@mts241alikhlash/ui'
import { computed, h, ref } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ActionCell } from '@mts241alikhlash/ui'
import FundingSourceFormDialog from '../components/FundingSourceFormDialog.vue'
import ReferenceListCard from '../components/ReferenceListCard.vue'
import { useReferenceCrud } from '../composables/useReferenceCrud'
import { referenceDataService } from '../services/referenceDataService'
import type {
  CreateFundingSourceInput,
  InventoryFundingSource,
  UpdateFundingSourceInput,
} from '../types'

const { can } = useRoleGuard()
const crud = useReferenceCrud<
  InventoryFundingSource,
  CreateFundingSourceInput,
  UpdateFundingSourceInput
>({
  key: 'funding-sources',
  noun: 'sumber dana',
  Noun: 'Sumber dana',
  list: referenceDataService.listFundingSources,
  create: referenceDataService.createFundingSource,
  update: referenceDataService.updateFundingSource,
  remove: referenceDataService.deleteFundingSource,
})

const dialogOpen = ref(false)
const editing = ref<InventoryFundingSource | null>(null)

function openCreate() {
  editing.value = null
  dialogOpen.value = true
}

function openEdit(item: InventoryFundingSource) {
  editing.value = item
  dialogOpen.value = true
}

async function handleCreate(payload: CreateFundingSourceInput) {
  try {
    await crud.createMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch {
    return
  }
}

async function handleUpdate(payload: {
  id: string
  data: UpdateFundingSourceInput
}) {
  try {
    await crud.updateMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch {
    return
  }
}

async function handleDelete(
  item: InventoryFundingSource,
  callbacks: DeleteActionCallbacks,
) {
  callbacks.setLoading(true)
  try {
    await crud.deleteMutation.mutateAsync(item.id)
    callbacks.closeAlert()
  } catch {
    return
  } finally {
    callbacks.setLoading(false)
  }
}

const columns = computed<DataTableColumnDef<InventoryFundingSource>[]>(() => {
  const base: DataTableColumnDef<InventoryFundingSource>[] = [
    {
      id: 'no',
      header: 'No',
      cell: ({ row }) => row.index + 1,
      enableSorting: false,
      enableHiding: false,
    },
    { accessorKey: 'code', header: 'Kode' },
    { accessorKey: 'name', header: 'Nama' },
    {
      accessorKey: 'description',
      header: 'Keterangan',
      cell: ({ row }) => row.original.description ?? '-',
    },
  ]

  if (
    can('inventory-reference-data.update') ||
    can('inventory-reference-data.delete')
  ) {
    base.push({
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      enableHiding: false,
      cell: ({ row }) =>
        h(ActionCell, {
          hideEdit: !can('inventory-reference-data.update'),
          hideDelete: !can('inventory-reference-data.delete'),
          deleteTitle: 'Hapus Sumber Dana?',
          deleteDescription: `Apakah Anda yakin ingin menghapus sumber dana "${row.original.name}"?`,
          onEdit: () => openEdit(row.original),
          onDelete: (callbacks: DeleteActionCallbacks) => {
            void handleDelete(row.original, callbacks)
          },
        }),
    })
  }
  return base
})
</script>

<template>
  <ReferenceListCard
    title="Sumber Dana"
    create-label="Tambah Sumber Dana"
    search-label="Cari kode atau nama sumber dana"
    item-label="sumber dana"
    :can-create="can('inventory-reference-data.create')"
    :columns="columns"
    :items="crud.items.value"
    :is-loading="crud.isPending.value"
    :error-message="crud.loadError.value"
    :search="crud.search.value"
    @update:search="crud.search.value = $event"
    @create="openCreate"
    @retry="void crud.refetch()"
  >
    <FundingSourceFormDialog
      v-model:open="dialogOpen"
      :item="editing"
      :is-saving="crud.isSaving.value"
      @create="handleCreate"
      @update="handleUpdate"
    />
  </ReferenceListCard>
</template>
