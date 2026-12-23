<script setup lang="ts">
import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
} from '@mts241alikhlash/ui'
import { computed, h, ref } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import ConditionFormDialog from '../components/ConditionFormDialog.vue'
import ReferenceListCard from '../components/ReferenceListCard.vue'
import { useReferenceCrud } from '../composables/useReferenceCrud'
import { referenceDataService } from '../services/referenceDataService'
import type {
  CreateConditionInput,
  InventoryCondition,
  UpdateConditionInput,
} from '../types'

const { can } = useRoleGuard()
const crud = useReferenceCrud<
  InventoryCondition,
  CreateConditionInput,
  UpdateConditionInput
>({
  key: 'conditions',
  noun: 'kondisi aset',
  Noun: 'Kondisi aset',
  list: referenceDataService.listConditions,
  create: referenceDataService.createCondition,
  update: referenceDataService.updateCondition,
  remove: referenceDataService.deleteCondition,
})

const dialogOpen = ref(false)
const editing = ref<InventoryCondition | null>(null)

function openCreate() {
  editing.value = null
  dialogOpen.value = true
}

function openEdit(item: InventoryCondition) {
  editing.value = item
  dialogOpen.value = true
}

async function handleCreate(payload: CreateConditionInput) {
  try {
    await crud.createMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch {
    return
  }
}

async function handleUpdate(payload: {
  id: string
  data: UpdateConditionInput
}) {
  try {
    await crud.updateMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch {
    return
  }
}

async function handleDelete(
  item: InventoryCondition,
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

const columns = computed<DataTableColumnDef<InventoryCondition>[]>(() => {
  const base: DataTableColumnDef<InventoryCondition>[] = [
    {
      id: 'no',
      header: 'No',
      cell: ({ row }) => row.index + 1,
      enableSorting: false,
      enableHiding: false,
    },
    { accessorKey: 'code', header: 'Kode' },
    { accessorKey: 'name', header: 'Nama Kondisi' },
    {
      accessorKey: 'isUsable',
      header: 'Layak Pakai',
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isUsable ? 'default' : 'destructive' },
          () => (row.original.isUsable ? 'Layak' : 'Tidak Layak'),
        ),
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
          deleteTitle: 'Hapus Kondisi Aset?',
          deleteDescription: `Apakah Anda yakin ingin menghapus kondisi "${row.original.name}"?`,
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
    title="Kondisi Aset"
    create-label="Tambah Kondisi"
    search-label="Cari kode atau nama kondisi"
    item-label="kondisi"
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
    <ConditionFormDialog
      v-model:open="dialogOpen"
      :item="editing"
      :is-saving="crud.isSaving.value"
      @create="handleCreate"
      @update="handleUpdate"
    />
  </ReferenceListCard>
</template>
