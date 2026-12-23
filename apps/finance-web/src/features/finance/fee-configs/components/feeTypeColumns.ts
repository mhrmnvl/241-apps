import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Power } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { BILLING_CYCLE_LABELS } from '../../shared/config'
import type {
  AccountItem,
  FeeTypeItem,
  FundItem,
  TableColumn,
} from '../../shared/types'

export function createFeeTypeColumns(options: {
  fundsById: ReadonlyMap<string, FundItem>
  accountsById: ReadonlyMap<string, AccountItem>
  canManage: boolean
  onEdit: (row: FeeTypeItem) => void
  onToggleStatus: (row: FeeTypeItem) => void
}): TableColumn<FeeTypeItem>[] {
  return [
    {
      accessorKey: 'code',
      header: 'Kode',
      meta: { mobileLabel: 'Kode' },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.code),
    },
    {
      accessorKey: 'name',
      header: 'Nama Jenis Biaya',
      meta: { strong: true, mobile: 'title' },
      cell: ({ row }) => row.original.name,
    },
    {
      id: 'fundId',
      accessorFn: (row) =>
        options.fundsById.get(row.fundId)?.name ?? row.fundId,
      header: 'Pos Dana',
      meta: {
        mobileLabel: 'Pos Dana',
        mobileValue: (row: FeeTypeItem) =>
          options.fundsById.get(row.fundId)?.name ?? row.fundId,
      },
      cell: ({ row }) =>
        options.fundsById.get(row.original.fundId)?.name ?? row.original.fundId,
    },
    {
      accessorKey: 'billingCycle',
      header: 'Siklus',
      meta: {
        align: 'center',
        mobileLabel: 'Siklus',
        mobileValue: (row: FeeTypeItem) =>
          BILLING_CYCLE_LABELS[row.billingCycle],
      },
      cell: ({ row }) => BILLING_CYCLE_LABELS[row.original.billingCycle],
    },
    {
      id: 'coaMapping',
      accessorFn: (row) =>
        options.accountsById.get(row.revenueCoaId)?.code ?? row.revenueCoaId,
      header: 'COA Piutang / Pendapatan',
      meta: {
        mobileLabel: 'Akun COA',
        mobileValue: (row: FeeTypeItem) =>
          `${options.accountsById.get(row.receivableCoaId)?.code ?? '-'} / ${options.accountsById.get(row.revenueCoaId)?.code ?? '-'}`,
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          `${options.accountsById.get(row.original.receivableCoaId)?.code ?? '-'} / ${options.accountsById.get(row.original.revenueCoaId)?.code ?? '-'}`,
        ),
    },
    {
      accessorKey: 'defaultAmount',
      header: 'Tarif Default',
      meta: {
        align: 'right',
        mobileLabel: 'Tarif Default',
        mobileValue: (row: FeeTypeItem) => formatRupiah(row.defaultAmount),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium tabular-nums whitespace-nowrap' },
          formatRupiah(row.original.defaultAmount),
        ),
    },
    {
      accessorKey: 'isActive',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: FeeTypeItem) =>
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
          'data-fee-type-id': row.original.id,
          editLabel: 'Ubah',
          hideEdit: !options.canManage,
          hideDelete: true,
          items: options.canManage
            ? [
                {
                  label: row.original.isActive ? 'Nonaktifkan' : 'Aktifkan',
                  icon: Power,
                  onClick: () => options.onToggleStatus(row.original),
                },
              ]
            : [],
          onEdit: () => options.onEdit(row.original),
        }),
    },
  ]
}
