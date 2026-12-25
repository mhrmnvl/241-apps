<script setup lang="ts">
import type { TableColumn } from '@mts241alikhlash/ui'
import CategoryFormDialog from '../components/CategoryFormDialog.vue'
import ReferenceListPage from '../components/ReferenceListPage.vue'
import { referenceDataService } from '../services/referenceDataService'
import type { InventoryCategory } from '../types'

const resource = {
  key: 'categories',
  list: referenceDataService.listCategories,
  create: referenceDataService.createCategory,
  update: referenceDataService.updateCategory,
  remove: referenceDataService.deleteCategory,
}

const detailColumns: TableColumn<InventoryCategory>[] = [
  { accessorKey: 'code', header: 'Kode' },
  { accessorKey: 'name', header: 'Nama', meta: { mobile: 'title' } },
  {
    accessorKey: 'depreciationRatePercent',
    header: 'Penyusutan Tahunan',
    cell: ({ row }) => `${row.original.depreciationRatePercent}%`,
  },
]
</script>

<template>
  <ReferenceListPage
    title="Kategori Aset"
    label="Kategori"
    :resource="resource"
    :detail-columns="detailColumns"
  >
    <template #dialog="{ open, setOpen, item, isSaving, create, update }">
      <CategoryFormDialog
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
