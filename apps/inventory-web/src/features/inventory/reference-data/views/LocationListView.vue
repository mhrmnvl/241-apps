<script setup lang="ts">
import type { TableColumn } from '@mts241alikhlash/ui'
import LocationFormDialog from '../components/LocationFormDialog.vue'
import ReferenceListPage from '../components/ReferenceListPage.vue'
import { referenceDataService } from '../services/referenceDataService'
import type { InventoryLocation } from '../types'

const resource = {
  key: 'locations',
  list: referenceDataService.listLocations,
  create: referenceDataService.createLocation,
  update: referenceDataService.updateLocation,
  remove: referenceDataService.deleteLocation,
}

const detailColumns: TableColumn<InventoryLocation>[] = [
  { accessorKey: 'code', header: 'Kode' },
  { accessorKey: 'name', header: 'Nama', meta: { mobile: 'title' } },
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
</script>

<template>
  <ReferenceListPage
    title="Daftar Lokasi"
    label="Lokasi"
    :resource="resource"
    :detail-columns="detailColumns"
  >
    <template #dialog="{ open, setOpen, item, isSaving, create, update }">
      <LocationFormDialog
        :open="open"
        :item="item"
        :is-saving="isSaving"
        @update:open="setOpen"
        @create="create"
        @update="update"
      />
    </template>
  </ReferenceListPage>
</template>
