import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Power } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { FeePackageItem, TableColumn } from '../../shared/types'

export function sumFeePackageAmount(pkg: FeePackageItem): number {
  return pkg.items.reduce((acc, item) => acc + item.amount, 0)
}

export function createFeePackageColumns(options: {
  canManage: boolean
  onEdit: (row: FeePackageItem) => void
  onToggleStatus: (row: FeePackageItem) => void
}): TableColumn<FeePackageItem>[] {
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
      header: 'Nama Paket',
      meta: { strong: true, mobile: 'title' },
      cell: ({ row }) => row.original.name,
    },
    {
      accessorKey: 'maxInstallmentSemesters',
      header: 'Maks. Cicilan',
      meta: {
        align: 'center',
        mobileLabel: 'Maks. Cicilan',
        mobileValue: (row: FeePackageItem) =>
          `${row.maxInstallmentSemesters} semester`,
      },
      cell: ({ row }) => `${row.original.maxInstallmentSemesters} semester`,
    },
    {
      id: 'itemCount',
      accessorFn: (row) => row.items.length,
      header: 'Komponen',
      meta: {
        align: 'center',
        mobileLabel: 'Komponen',
        mobileValue: (row: FeePackageItem) => `${row.items.length} item`,
      },
      cell: ({ row }) => `${row.original.items.length} item`,
    },
    {
      id: 'totalAmount',
      accessorFn: (row) => sumFeePackageAmount(row),
      header: 'Total Paket',
      meta: {
        align: 'right',
        mobileLabel: 'Total Paket',
        mobileValue: (row: FeePackageItem) =>
          formatRupiah(sumFeePackageAmount(row)),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium tabular-nums whitespace-nowrap' },
          formatRupiah(sumFeePackageAmount(row.original)),
        ),
    },
    {
      accessorKey: 'isActive',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: FeePackageItem) =>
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
          'data-fee-package-id': row.original.id,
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
