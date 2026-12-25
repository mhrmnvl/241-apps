<script setup lang="ts">
import type { TableColumn } from '@mts241alikhlash/ui'
import FundingSourceFormDialog from '../components/FundingSourceFormDialog.vue'
import ReferenceListPage from '../components/ReferenceListPage.vue'
import { referenceDataService } from '../services/referenceDataService'
import type { InventoryFundingSource } from '../types'

const resource = {
  key: 'funding-sources',
  list: referenceDataService.listFundingSources,
  create: referenceDataService.createFundingSource,
  update: referenceDataService.updateFundingSource,
  remove: referenceDataService.deleteFundingSource,
}

const detailColumns: TableColumn<InventoryFundingSource>[] = [
  { accessorKey: 'code', header: 'Kode' },
  { accessorKey: 'name', header: 'Nama', meta: { mobile: 'title' } },
  {
    accessorKey: 'description',
    header: 'Keterangan',
    cell: ({ row }) => row.original.description ?? '-',
  },
]
</script>

<template>
  <ReferenceListPage
    title="Sumber Dana"
    label="Sumber Dana"
    :resource="resource"
    :detail-columns="detailColumns"
  >
    <template #dialog="{ open, setOpen, item, isSaving, create, update }">
      <FundingSourceFormDialog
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
