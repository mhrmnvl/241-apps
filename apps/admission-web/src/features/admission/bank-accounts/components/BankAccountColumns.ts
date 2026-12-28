import type { TableColumn } from '@mts241alikhlash/ui'
import { ActionCell, confirmedDelete } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { h } from 'vue'
import type { BankAccountDto } from '../types'

interface BankAccountColumnCallbacks {
  canUpdate: boolean
  canDelete: boolean
  onEdit: (account: BankAccountDto) => void
  onDelete: (account: BankAccountDto) => Promise<void>
}

export function buildBankAccountColumns(
  cb: BankAccountColumnCallbacks,
): TableColumn<BankAccountDto>[] {
  return [
    {
      id: 'no',
      header: 'No',
      enableSorting: false,
      cell: ({ row }) => row.index + 1,
    },
    { accessorKey: 'bankName', header: 'Bank', meta: { strong: true } },
    { accessorKey: 'accountNumber', header: 'No. Rekening' },
    { accessorKey: 'accountHolder', header: 'Atas Nama' },
    {
      id: 'isActive',
      header: 'Status',
      meta: {
        align: 'center',
        mobileValue: (row) => (row.isActive ? 'Aktif' : 'Nonaktif'),
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isActive ? 'default' : 'secondary' },
          () => (row.original.isActive ? 'Aktif' : 'Nonaktif'),
        ),
    },
    ...(cb.canUpdate || cb.canDelete
      ? [
          {
            id: 'actions',
            header: 'Aksi',
            enableSorting: false,
            cell: ({ row }: { row: { original: BankAccountDto } }) =>
              h(ActionCell, {
                hideEdit: !cb.canUpdate,
                hideDelete: !cb.canDelete,
                onEdit: () => cb.onEdit(row.original),
                deleteTitle: 'Hapus rekening?',
                deleteDescription: `Rekening ${row.original.bankName} (${row.original.accountNumber}) akan dihapus permanen.`,
                onDelete: confirmedDelete(() => cb.onDelete(row.original)),
              }),
          },
        ]
      : []),
  ]
}
