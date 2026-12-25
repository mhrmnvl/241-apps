<script setup lang="ts">
import { h } from 'vue'
import type { TableColumn } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import StatusFormDialog from '../components/StatusFormDialog.vue'
import ReferenceListPage from '../components/ReferenceListPage.vue'
import { statusProtectionState } from '../schemas/referenceSchemas'
import { referenceDataService } from '../services/referenceDataService'
import { SYSTEM_KEY_LABELS } from '../types'
import type { InventoryStatus } from '../types'

const resource = {
  key: 'statuses',
  list: referenceDataService.listStatuses,
  create: referenceDataService.createStatus,
  update: referenceDataService.updateStatus,
  remove: referenceDataService.deleteStatus,
}

const detailColumns: TableColumn<InventoryStatus>[] = [
  { accessorKey: 'code', header: 'Kode' },
  { accessorKey: 'name', header: 'Nama', meta: { mobile: 'title' } },
  {
    accessorKey: 'allowTransactions',
    header: 'Bisa Dipinjam',
    cell: ({ row }) =>
      h(
        Badge,
        { variant: row.original.allowTransactions ? 'default' : 'destructive' },
        () => (row.original.allowTransactions ? 'Diizinkan' : 'Dilarang'),
      ),
  },
  {
    accessorKey: 'systemKey',
    header: 'Peran Sistem',
    cell: ({ row }) => {
      const key = row.original.systemKey
      if (!key) return '-'
      return h(Badge, { variant: 'outline' }, () => SYSTEM_KEY_LABELS[key])
    },
  },
]
</script>

<template>
  <ReferenceListPage
    title="Status Aset"
    label="Status"
    :resource="resource"
    :detail-columns="detailColumns"
    :is-deletable="(item) => statusProtectionState(item).canDelete"
  >
    <template
      #dialog="{ open, setOpen, item, items, isSaving, create, update }"
    >
      <StatusFormDialog
        :open="open"
        :item="item"
        :is-saving="isSaving"
        :existing-statuses="items"
        @update:open="setOpen"
        @create="create"
        @update="update"
      />
    </template>
  </ReferenceListPage>
</template>
