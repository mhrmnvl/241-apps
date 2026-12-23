<script setup lang="ts">
import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
} from '@mts241alikhlash/ui'
import { computed, h, ref } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ActionCell } from '@mts241alikhlash/ui'
import CategoryFormDialog from '../components/CategoryFormDialog.vue'
import ReferenceListCard from '../components/ReferenceListCard.vue'
import { useReferenceCrud } from '../composables/useReferenceCrud'
import { referenceDataService } from '../services/referenceDataService'
import type {
  CreateCategoryInput,
  InventoryCategory,
  UpdateCategoryInput,
} from '../types'

const { can } = useRoleGuard()
const crud = useReferenceCrud<
  InventoryCategory,
  CreateCategoryInput,
  UpdateCategoryInput
>({
  key: 'categories',
  noun: 'kategori aset',
  Noun: 'Kategori aset',
  list: referenceDataService.listCategories,
  create: referenceDataService.createCategory,
  update: referenceDataService.updateCategory,
  remove: referenceDataService.deleteCategory,
})

const dialogOpen = ref(false)
const editing = ref<InventoryCategory | null>(null)

function openCreate() {
  editing.value = null
  dialogOpen.value = true
}

function openEdit(item: InventoryCategory) {
  editing.value = item
  dialogOpen.value = true
}

async function handleCreate(payload: CreateCategoryInput) {
  try {
    await crud.createMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch {
    return
  }
}

async function handleUpdate(payload: {
  id: string
  data: UpdateCategoryInput
}) {
  try {
    await crud.updateMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch {
    return
  }
}

async function handleDelete(
  item: InventoryCategory,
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

const columns = computed<DataTableColumnDef<InventoryCategory>[]>(() => {
  const base: DataTableColumnDef<InventoryCategory>[] = [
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
      accessorKey: 'depreciationRatePercent',
      header: 'Penyusutan Tahunan',
      cell: ({ row }) => `${row.original.depreciationRatePercent}%`,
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
          deleteTitle: 'Hapus Kategori Aset?',
          deleteDescription: `Apakah Anda yakin ingin menghapus kategori "${row.original.name}"?`,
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
    title="Kategori Aset"
    create-label="Tambah Kategori"
    search-label="Cari kode atau nama kategori"
    item-label="kategori"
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
    <CategoryFormDialog
      v-model:open="dialogOpen"
      :item="editing"
      :is-saving="crud.isSaving.value"
      @create="handleCreate"
      @update="handleUpdate"
    />
  </ReferenceListCard>
</template>
