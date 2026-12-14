<script setup lang="ts">
import { computed, h } from 'vue'
import { Power } from '@lucide/vue'
import { ActionCell, DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { CASH_ACCOUNT_TYPE_LABELS } from '../../shared/config'
import type {
  AccountItem,
  CashAccountItem,
  TableColumn,
} from '../../shared/types'

const props = defineProps<{
  cashAccounts: CashAccountItem[]
  accounts: AccountItem[]
  isLoading: boolean
  isError: boolean
}>()

const emit = defineEmits<{
  edit: [cashAccount: CashAccountItem]
  toggleStatus: [cashAccount: CashAccountItem]
  retry: []
}>()

const coaLookup = computed(
  () => new Map(props.accounts.map((acc) => [acc.id, acc])),
)

function coaLabel(coaAccountId: string): string {
  const acc = coaLookup.value.get(coaAccountId)
  return acc ? `${acc.code} - ${acc.name}` : coaAccountId
}

const columns = computed<TableColumn<CashAccountItem>[]>(() => [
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
    header: 'Nama Akun Kas / Bank',
    meta: {
      strong: true,
      mobile: 'title',
    },
  },
  {
    accessorKey: 'type',
    header: 'Jenis',
    meta: {
      align: 'center',
      mobileLabel: 'Jenis',
      mobileValue: (row: CashAccountItem) => CASH_ACCOUNT_TYPE_LABELS[row.type],
    },
    cell: ({ row }) => CASH_ACCOUNT_TYPE_LABELS[row.original.type],
  },
  {
    accessorKey: 'bankName',
    header: 'Bank',
    meta: {
      align: 'left',
      mobileLabel: 'Bank',
      mobileValue: (row: CashAccountItem) => row.bankName || '-',
    },
    cell: ({ row }) => row.original.bankName || '-',
  },
  {
    accessorKey: 'accountNumber',
    header: 'No. Rekening',
    meta: {
      align: 'left',
      mobileLabel: 'No. Rekening',
      mobileValue: (row: CashAccountItem) => row.accountNumber || '-',
    },
    cell: ({ row }) =>
      h('span', { class: 'tabular-nums' }, row.original.accountNumber || '-'),
  },
  {
    id: 'coa',
    header: 'Akun COA',
    meta: {
      align: 'left',
      mobileLabel: 'Akun COA',
      mobileValue: (row: CashAccountItem) => coaLabel(row.coaAccountId),
      sortValue: (row: CashAccountItem) => coaLabel(row.coaAccountId),
    },
    cell: ({ row }) => coaLabel(row.original.coaAccountId),
  },
  {
    accessorKey: 'isDefault',
    header: 'Utama',
    meta: {
      align: 'center',
      mobileLabel: 'Utama',
      mobileValue: (row: CashAccountItem) => (row.isDefault ? 'Ya' : '-'),
    },
    cell: ({ row }) => (row.original.isDefault ? 'Ya' : '-'),
  },
  {
    accessorKey: 'isActive',
    header: 'Status',
    meta: {
      align: 'center',
      mobileLabel: 'Status',
      mobileValue: (row: CashAccountItem) =>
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
  <div class="space-y-4">
    <Alert
      v-if="isError"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat akun kas</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Daftar akun kas dan bank gagal dimuat.</span>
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
      mobile="cards"
      :columns="columns"
      :data="cashAccounts"
      :is-loading="isLoading"
      hide-pagination
      hide-per-page
      item-label="akun kas"
    >
      <template #empty>
        <DataTableEmpty
          message="Belum ada akun kas atau bank yang terdaftar."
        />
      </template>
    </DataTable>
  </div>
</template>
