import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { formatAccountingDate, formatRupiah } from '../../shared/format'
import type { StudentSavingsAccountItem, TableColumn } from '../../shared/types'

export function createSavingsAccountColumns(options: {
  onView: (row: StudentSavingsAccountItem) => void
}): TableColumn<StudentSavingsAccountItem>[] {
  return [
    {
      id: 'studentNis',
      accessorKey: 'studentNis',
      header: 'NIS',
      meta: {
        mobileLabel: 'NIS',
        mobileValue: (row: StudentSavingsAccountItem) => row.studentNis ?? '-',
      },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.studentNis ?? '-'),
    },
    {
      id: 'studentName',
      accessorKey: 'studentName',
      header: 'Nama Santri',
      meta: {
        strong: true,
        mobile: 'title',
        mobileValue: (row: StudentSavingsAccountItem) =>
          row.studentName ?? row.userId,
      },
      cell: ({ row }) => row.original.studentName ?? row.original.userId,
    },
    {
      id: 'currentBalance',
      accessorKey: 'currentBalance',
      header: 'Saldo Tabungan',
      meta: {
        align: 'right',
        sortable: true,
        mobileLabel: 'Saldo Tabungan',
        mobileValue: (row: StudentSavingsAccountItem) =>
          formatRupiah(row.currentBalance),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium tabular-nums whitespace-nowrap' },
          formatRupiah(row.original.currentBalance),
        ),
    },
    {
      id: 'isActive',
      accessorKey: 'isActive',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: StudentSavingsAccountItem) =>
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
      id: 'updatedAt',
      accessorKey: 'updatedAt',
      header: 'Mutasi Terakhir',
      meta: {
        sortable: true,
        mobileLabel: 'Mutasi Terakhir',
        mobileValue: (row: StudentSavingsAccountItem) =>
          formatAccountingDate(row.updatedAt),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
          formatAccountingDate(row.original.updatedAt),
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Button,
          {
            type: 'button',
            variant: 'ghost',
            size: 'sm',
            'data-testid': `savings-detail-button-${row.original.userId}`,
            onClick: () => options.onView(row.original),
          },
          () => 'Detail',
        ),
    },
  ]
}
