<script setup lang="ts">
import { computed, h } from 'vue'
import { Power } from '@lucide/vue'
import { ActionCell, DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  CATEGORY_DIRECTION_LABELS,
  CATEGORY_SCOPE_LABELS,
} from '../../shared/config'
import type {
  AccountItem,
  TableColumn,
  TransactionCategoryItem,
} from '../../shared/types'

const props = defineProps<{
  categories: TransactionCategoryItem[]
  accounts: AccountItem[]
  isLoading: boolean
  isError: boolean
}>()

const emit = defineEmits<{
  edit: [category: TransactionCategoryItem]
  toggleStatus: [category: TransactionCategoryItem]
  retry: []
}>()

const accountLookup = computed(
  () => new Map(props.accounts.map((acc) => [acc.id, acc])),
)

function coaLabel(accountId: string): string {
  const acc = accountLookup.value.get(accountId)
  return acc ? `${acc.code} - ${acc.name}` : accountId
}

const columns = computed<TableColumn<TransactionCategoryItem>[]>(() => [
  {
    accessorKey: 'code',
    header: 'Kode',
    meta: {
      align: 'left',
      mobileLabel: 'Kode',
    },
    cell: ({ row }) => h('span', { class: 'tabular-nums' }, row.original.code),
  },
  {
    accessorKey: 'name',
    header: 'Nama Kategori',
    meta: {
      strong: true,
      mobile: 'title',
    },
  },
  {
    accessorKey: 'direction',
    header: 'Arah',
    meta: {
      align: 'center',
      mobileLabel: 'Arah',
      mobileValue: (row: TransactionCategoryItem) =>
        CATEGORY_DIRECTION_LABELS[row.direction],
    },
    cell: ({ row }) =>
      h(
        Badge,
        {
          variant:
            row.original.direction === 'INFLOW' ? 'success' : 'destructive',
        },
        () => CATEGORY_DIRECTION_LABELS[row.original.direction],
      ),
  },
  {
    accessorKey: 'scope',
    header: 'Cakupan',
    meta: {
      align: 'center',
      mobileLabel: 'Cakupan',
      mobileValue: (row: TransactionCategoryItem) =>
        CATEGORY_SCOPE_LABELS[row.scope],
    },
    cell: ({ row }) => CATEGORY_SCOPE_LABELS[row.original.scope],
  },
  {
    id: 'coaAccount',
    header: 'Akun COA',
    meta: {
      align: 'left',
      truncate: true,
      mobileLabel: 'Akun COA',
      mobileValue: (row: TransactionCategoryItem) => coaLabel(row.coaAccountId),
      sortValue: (row: TransactionCategoryItem) => coaLabel(row.coaAccountId),
    },
    cell: ({ row }) => coaLabel(row.original.coaAccountId),
  },
  {
    accessorKey: 'isActive',
    header: 'Status',
    meta: {
      align: 'center',
      mobileLabel: 'Status',
      mobileValue: (row: TransactionCategoryItem) =>
        row.isActive ? 'Aktif' : 'Nonaktif',
    },
    cell: ({ row }) =>
      h(
        Badge,
        { variant: row.original.isActive ? 'success' : 'secondary' },
        () => (row.original.isActive ? 'Aktif' : 'Nonaktif'),
      ),
  },
  {
    id: 'actions',
    header: 'Aksi',
    enableSorting: false,
    meta: { align: 'center' },
    cell: ({ row }) =>
      h(ActionCell, {
        editLabel: 'Ubah',
        hideDelete: true,
        items: [
          {
            label: row.original.isActive ? 'Nonaktifkan' : 'Aktifkan',
            icon: Power,
            onClick: () => emit('toggleStatus', row.original),
          },
        ],
        onEdit: () => emit('edit', row.original),
      }),
  },
])
</script>

<template>
  <div
    class="py-1 pl-8"
    data-testid="fund-categories-expanded"
  >
    <Alert
      v-if="isError"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat kategori</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Daftar kategori untuk pos ini gagal dimuat.</span>
        <Button
          type="button"
          variant="outline"
          @click="emit('retry')"
        >
          Muat Ulang
        </Button>
      </AlertDescription>
    </Alert>

    <DataTable
      v-else
      :columns="columns"
      :data="categories"
      :is-loading="isLoading"
      hide-pagination
      hide-per-page
      item-label="kategori"
    >
      <template #empty>
        <DataTableEmpty
          message="Belum ada kategori transaksi pada pos ini. Tambahkan kategori untuk memetakan pemasukan atau pengeluaran ke akun COA."
        />
      </template>
    </DataTable>
  </div>
</template>
