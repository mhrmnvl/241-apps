<script setup lang="ts">
import { h } from 'vue'
import type { TableColumn } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import ConditionFormDialog from '../components/ConditionFormDialog.vue'
import ReferenceListPage from '../components/ReferenceListPage.vue'
import { referenceDataService } from '../services/referenceDataService'
import type { InventoryCondition } from '../types'

const resource = {
  key: 'conditions',
  list: referenceDataService.listConditions,
  create: referenceDataService.createCondition,
  update: referenceDataService.updateCondition,
  remove: referenceDataService.deleteCondition,
}

const detailColumns: TableColumn<InventoryCondition>[] = [
  { accessorKey: 'code', header: 'Kode' },
  { accessorKey: 'name', header: 'Nama', meta: { mobile: 'title' } },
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
</script>

<template>
  <ReferenceListPage
    title="Kondisi Aset"
    label="Kondisi"
    :resource="resource"
    :detail-columns="detailColumns"
  >
    <template #dialog="{ open, setOpen, item, isSaving, create, update }">
      <ConditionFormDialog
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
