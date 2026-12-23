<script setup lang="ts">
import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
} from '@mts241alikhlash/ui'
import { computed, h, ref } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import ReferenceListCard from '../components/ReferenceListCard.vue'
import StatusFormDialog from '../components/StatusFormDialog.vue'
import { useReferenceCrud } from '../composables/useReferenceCrud'
import { statusProtectionState } from '../schemas/referenceSchemas'
import { referenceDataService } from '../services/referenceDataService'
import { SYSTEM_KEY_LABELS } from '../types'
import type {
  CreateStatusInput,
  InventoryStatus,
  UpdateStatusInput,
} from '../types'

const { can } = useRoleGuard()
const crud = useReferenceCrud<
  InventoryStatus,
  CreateStatusInput,
  UpdateStatusInput
>({
  key: 'statuses',
  noun: 'status aset',
  Noun: 'Status aset',
  list: referenceDataService.listStatuses,
  create: referenceDataService.createStatus,
  update: referenceDataService.updateStatus,
  remove: referenceDataService.deleteStatus,
})

const dialogOpen = ref(false)
const editing = ref<InventoryStatus | null>(null)

function openCreate() {
  editing.value = null
  dialogOpen.value = true
}

function openEdit(item: InventoryStatus) {
  editing.value = item
  dialogOpen.value = true
}

async function handleCreate(payload: CreateStatusInput) {
  try {
    await crud.createMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch {
    return
  }
}

async function handleUpdate(payload: { id: string; data: UpdateStatusInput }) {
  try {
    await crud.updateMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch {
    return
  }
}

async function handleDelete(
  item: InventoryStatus,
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

const columns = computed<DataTableColumnDef<InventoryStatus>[]>(() => {
  const base: DataTableColumnDef<InventoryStatus>[] = [
    {
      id: 'no',
      header: 'No',
      cell: ({ row }) => row.index + 1,
      enableSorting: false,
      enableHiding: false,
    },
    { accessorKey: 'code', header: 'Kode' },
    { accessorKey: 'name', header: 'Nama Status' },
    {
      accessorKey: 'allowTransactions',
      header: 'Bisa Dipinjam',
      cell: ({ row }) =>
        h(
          Badge,
          {
            variant: row.original.allowTransactions ? 'default' : 'destructive',
          },
          () => (row.original.allowTransactions ? 'Diizinkan' : 'Dilarang'),
        ),
    },
    {
      accessorKey: 'systemKey',
      header: 'Peran Sistem',
      cell: ({ row }) => {
        const key = row.original.systemKey
        if (!key) {
          return h('span', { class: 'text-muted-foreground' }, '-')
        }
        return h(Badge, { variant: 'outline' }, () => SYSTEM_KEY_LABELS[key])
      },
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
      cell: ({ row }) => {
        const protection = statusProtectionState(row.original)
        return h(ActionCell, {
          hideEdit: !can('inventory-reference-data.update'),
          hideDelete:
            !can('inventory-reference-data.delete') || !protection.canDelete,
          deleteTitle: 'Hapus Status Aset?',
          deleteDescription: `Apakah Anda yakin ingin menghapus status "${row.original.name}"?`,
          onEdit: () => openEdit(row.original),
          onDelete: (callbacks: DeleteActionCallbacks) => {
            void handleDelete(row.original, callbacks)
          },
        })
      },
    })
  }
  return base
})
</script>

<template>
  <ReferenceListCard
    title="Status Aset"
    create-label="Tambah Status"
    search-label="Cari kode atau nama status"
    item-label="status"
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
    <StatusFormDialog
      v-model:open="dialogOpen"
      :item="editing"
      :is-saving="crud.isSaving.value"
      :existing-statuses="crud.items.value"
      @create="handleCreate"
      @update="handleUpdate"
    />
  </ReferenceListCard>
</template>
