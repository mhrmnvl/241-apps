import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Eye } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import type { SavingsRecapItem, TableColumn } from '../../shared/types'

export function createSavingsRecapColumns(options: {
  onViewCard: (row: SavingsRecapItem) => void
}): TableColumn<SavingsRecapItem>[] {
  return [
    {
      id: 'nis',
      accessorFn: (row: SavingsRecapItem) => row.nis ?? '-',
      header: 'NIS',
      meta: {
        sortable: true,
        mobileLabel: 'NIS',
        mobileValue: (row: SavingsRecapItem) => row.nis ?? '-',
      },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.nis ?? '-'),
    },
    {
      id: 'studentName',
      accessorFn: (row: SavingsRecapItem) => row.studentName ?? row.userId,
      header: 'Nama Santri',
      meta: {
        strong: true,
        mobile: 'title',
        sortable: true,
        mobileValue: (row: SavingsRecapItem) => row.studentName ?? row.userId,
      },
      cell: ({ row }) => row.original.studentName ?? row.original.userId,
    },
    {
      id: 'gradeName',
      accessorFn: (row: SavingsRecapItem) => row.gradeName ?? '-',
      header: 'Kelas',
      meta: {
        sortable: true,
        sortKind: 'grade',
        mobileLabel: 'Kelas',
        mobileValue: (row: SavingsRecapItem) => row.gradeName ?? '-',
      },
      cell: ({ row }) => row.original.gradeName ?? '-',
    },
    {
      id: 'isActive',
      accessorKey: 'isActive',
      header: 'Status',
      meta: {
        align: 'center',
        sortable: true,
        mobileLabel: 'Status',
        mobileValue: (row: SavingsRecapItem) =>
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
      id: 'totalDeposits',
      accessorKey: 'totalDeposits',
      header: 'Total Setoran',
      meta: {
        align: 'right',
        sortable: true,
        mobileLabel: 'Total Setoran',
        mobileValue: (row: SavingsRecapItem) => formatRupiah(row.totalDeposits),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'text-success tabular-nums whitespace-nowrap' },
          formatRupiah(row.original.totalDeposits),
        ),
    },
    {
      id: 'totalWithdrawals',
      accessorKey: 'totalWithdrawals',
      header: 'Total Penarikan',
      meta: {
        align: 'right',
        sortable: true,
        mobileLabel: 'Total Penarikan',
        mobileValue: (row: SavingsRecapItem) =>
          formatRupiah(row.totalWithdrawals),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'text-destructive tabular-nums whitespace-nowrap' },
          formatRupiah(row.original.totalWithdrawals),
        ),
    },
    {
      id: 'currentBalance',
      accessorKey: 'currentBalance',
      header: 'Saldo Akhir',
      meta: {
        align: 'right',
        sortable: true,
        mobileLabel: 'Saldo Akhir',
        mobileValue: (row: SavingsRecapItem) =>
          formatRupiah(row.currentBalance),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-semibold tabular-nums whitespace-nowrap' },
          formatRupiah(row.original.currentBalance),
        ),
    },
    {
      id: 'actions',
      header: 'Kartu',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Button,
          {
            type: 'button',
            variant: 'ghost',
            size: 'sm',
            'data-testid': `savings-card-button-${row.original.userId}`,
            onClick: () => options.onViewCard(row.original),
          },
          () => [h(Eye, { 'aria-hidden': 'true' }), 'Kartu Tabungan'],
        ),
    },
  ]
}
