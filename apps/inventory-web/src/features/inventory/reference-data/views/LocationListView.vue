<script setup lang="ts">
import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
} from '@mts241alikhlash/ui'
import { computed, h, ref } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ActionCell } from '@mts241alikhlash/ui'
import LocationFormDialog from '../components/LocationFormDialog.vue'
import ReferenceListCard from '../components/ReferenceListCard.vue'
import { useReferenceCrud } from '../composables/useReferenceCrud'
import { referenceDataService } from '../services/referenceDataService'
import type {
  CreateLocationInput,
  InventoryLocation,
  UpdateLocationInput,
} from '../types'

const { can } = useRoleGuard()
const crud = useReferenceCrud<
  InventoryLocation,
  CreateLocationInput,
  UpdateLocationInput
>({
  key: 'locations',
  noun: 'lokasi',
  Noun: 'Lokasi',
  list: referenceDataService.listLocations,
  create: referenceDataService.createLocation,
  update: referenceDataService.updateLocation,
  remove: referenceDataService.deleteLocation,
})

const dialogOpen = ref(false)
const editing = ref<InventoryLocation | null>(null)

function openCreate() {
  editing.value = null
  dialogOpen.value = true
}

function openEdit(item: InventoryLocation) {
  editing.value = item
  dialogOpen.value = true
}

async function handleCreate(payload: CreateLocationInput) {
  try {
    await crud.createMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch {
    return
  }
}

async function handleUpdate(payload: {
  id: string
  data: UpdateLocationInput
}) {
  try {
    await crud.updateMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch {
    return
  }
}

async function handleDelete(
  item: InventoryLocation,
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

const columns = computed<DataTableColumnDef<InventoryLocation>[]>(() => {
  const base: DataTableColumnDef<InventoryLocation>[] = [
    {
      id: 'no',
      header: 'No',
      cell: ({ row }) => row.index + 1,
      enableSorting: false,
      enableHiding: false,
    },
    { accessorKey: 'code', header: 'Kode' },
    { accessorKey: 'name', header: 'Nama Lokasi' },
    {
      accessorKey: 'building',
      header: 'Gedung',
      cell: ({ row }) => row.original.building ?? '-',
    },
    {
      accessorKey: 'room',
      header: 'Ruangan',
      cell: ({ row }) => row.original.room ?? '-',
    },
    {
      accessorKey: 'rack',
      header: 'Rak',
      cell: ({ row }) => row.original.rack ?? '-',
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
          deleteTitle: 'Hapus Lokasi?',
          deleteDescription: `Apakah Anda yakin ingin menghapus lokasi "${row.original.name}"?`,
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
    title="Daftar Lokasi"
    create-label="Tambah Lokasi"
    search-label="Cari kode atau nama lokasi"
    item-label="lokasi"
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
    <LocationFormDialog
      v-model:open="dialogOpen"
      :item="editing"
      :is-saving="crud.isSaving.value"
      @create="handleCreate"
      @update="handleUpdate"
    />
  </ReferenceListCard>
</template>
